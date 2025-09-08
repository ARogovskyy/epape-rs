use core::ops::Deref;

use defmt::info;
use doublebuf::{Accessor, DoubleBuf, ReadGuard};
use epape_rs::{
    protocol::{AvailableDataRequest, BlockRequest, EpdLut, XferComplete},
    tags::{TagDB, TagDataInfo, DEFAULT_ATTEMPTS_LEFT},
};
use static_cell::ConstStaticCell;

use crate::{pics::EPaperPic, util::DataVerExt};

static DOUBLE_BUF: ConstStaticCell<DoubleBuf<Option<EPaperPic>>> =
    ConstStaticCell::new(DoubleBuf::from_values(Option::None, Option::None));

pub struct WebTagDB {
    /// The inner value of the picture. Care should be taken not to hold Refs to this
    /// across await-points.
    pub front: Accessor<'static, Option<EPaperPic>>,
}

pub fn init() -> (WebTagDB, Accessor<'static, Option<EPaperPic>>) {
    let (front, back) = DOUBLE_BUF.take().init();
    (WebTagDB { front }, back)
}

struct EPaperPicRef<'a>(ReadGuard<'a, 'static, Option<EPaperPic>>);

impl Deref for EPaperPicRef<'_> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.0.as_ref().unwrap().buffer()
    }
}

impl TagDB for WebTagDB {
    fn get_next_data_for_tag(&self, _adr: &AvailableDataRequest) -> TagDataInfo {
        info!("Data for tag was requested");
        let pic = self.front.read();
        let Some(ref pic) = *pic else {
            info!("We don't have a picture for this tag");
            return TagDataInfo::no_update(0);
        };

        let data_ver = pic.data_ver();
        let data = pic.buffer();

        info!(
            "Sending image with ID {=u64:x} to the tag",
            data_ver.into_u64()
        );

        TagDataInfo {
            data_ver,
            data_size: data.len().try_into().unwrap(),
            data_type: pic.format().into(),
            data_type_argument: EpdLut::NoRepeats.into(),
            next_check_in: 0,
            attempts_left: DEFAULT_ATTEMPTS_LEFT,
        }
    }

    fn get_data_content<'a>(
        &'a self,
        block_req: &BlockRequest,
    ) -> Option<impl Deref<Target = [u8]> + 'a> {
        info!(
            "Block {} for image {=u64:x} requested",
            block_req.block_id.0,
            block_req.data_ver.into_u64()
        );
        let pic = self.front.read();
        let stored_ver = pic.as_ref()?.data_ver();
        if stored_ver != block_req.data_ver {
            info!(
                "Requested image ({=u64:x}) different from ours ({=u64:x}), rejecting",
                block_req.data_ver.into_u64(),
                stored_ver.into_u64()
            );
            None
        } else {
            Some(EPaperPicRef(pic))
        }
    }

    fn notify_transfer_complete(&self, _xfc: &XferComplete) {
        info!("Transfer complete")
    }
}
