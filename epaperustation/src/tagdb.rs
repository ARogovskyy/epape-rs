use std::{
    ops::Deref,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

use async_watcher::{
    AsyncDebouncer,
    notify::{
        EventKind,
        event::{AccessKind, AccessMode},
    },
};
use epape_rs::{
    protocol::{AvailableDataRequest, BlockRequest, DataType, EpdLut, XferComplete},
    tags::{DEFAULT_ATTEMPTS_LEFT, TagDB, TagDataInfo},
};
use log::{error, info};

use crate::pics::{EPaperColorspace, EPaperPic, EPaperTagDataRef, load_and_convert};

pub struct FSTagDB {
    path: PathBuf,
    pic: Mutex<EPaperPic>,
}

fn is_correct_watcher_event(evt: &EventKind) -> bool {
    matches!(
        evt,
        EventKind::Access(AccessKind::Close(AccessMode::Write)) | EventKind::Modify(_)
    )
}

impl FSTagDB {
    pub fn new(path: &Path) -> anyhow::Result<Self> {
        Ok(Self {
            path: path.to_owned(),
            pic: Mutex::new(load_and_convert(path)?),
        })
    }

    pub async fn watcher(&self) -> anyhow::Result<()> {
        let (mut debouncer, mut file_events) =
            AsyncDebouncer::new_with_channel(Duration::from_secs(1), Some(Duration::from_secs(1)))
                .await?;

        debouncer.watcher().watch(
            &self.path,
            async_watcher::notify::RecursiveMode::NonRecursive,
        )?;

        while let Some(Ok(events)) = file_events.recv().await {
            if events
                .iter()
                .any(|e| is_correct_watcher_event(&e.event.kind))
            {
                // something changed, reload
                match load_and_convert(&self.path) {
                    Ok(new_pic) => {
                        *self.pic.lock().unwrap() = new_pic;
                        info!("Reloaded picture {}", self.path.display());
                    }
                    Err(err) => {
                        error!("Error opening picture: \n{}", err);
                    }
                };
            }
        }

        Ok(())
    }
}

impl TagDB for FSTagDB {
    fn get_next_data_for_tag(&self, _adr: &AvailableDataRequest) -> TagDataInfo {
        let pic = self.pic.lock().unwrap();

        let data_ver: [u8; 8] = md5::compute(&pic.data)[..8].try_into().unwrap();

        let data_type = match pic.format {
            EPaperColorspace::BlackWhite => DataType::ImgRaw1Bpp,
            EPaperColorspace::BlackWhiteRed => DataType::ImgRaw2Bpp,
        };

        TagDataInfo {
            data_ver: epape_rs::protocol::DataVer(data_ver),
            data_size: pic.data.len().try_into().unwrap(),
            data_type,
            data_type_argument: EpdLut::NoRepeats.into(),
            next_check_in: 0,
            attempts_left: DEFAULT_ATTEMPTS_LEFT,
        }
    }

    fn get_data_content<'a>(
        &'a self,
        block_req: &BlockRequest,
    ) -> Option<impl Deref<Target = [u8]> + 'a> {
        let pic = self.pic.lock().unwrap();

        info!(mac:display=block_req.src_mac, block:display=block_req.block_id; "Transferring block");
        Some(EPaperTagDataRef(pic))
    }

    fn notify_transfer_complete(&self, xfc: &XferComplete) {
        info!(mac:display=xfc.src_mac; "Transfer complete")
    }
}
