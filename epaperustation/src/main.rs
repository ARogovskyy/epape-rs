use std::{path::PathBuf, sync::Arc};

use anyhow::Context;
use clap::{Parser, command};
use epape_rs::{ExactIOAdapter, run_oepl_protocol};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_serial::{SerialPortBuilderExt, SerialStream};

use crate::tagdb::FSTagDB;

mod pics;
mod tagdb;

struct Serial {
    file: SerialStream,
}

impl ExactIOAdapter for Serial {
    type Error = tokio::io::Error;

    #[allow(refining_impl_trait)]
    async fn read_exact_async<'a>(&'a mut self, buf: &'a mut [u8]) -> Result<(), Self::Error> {
        self.file.read_exact(buf).await.map(|_| ())
    }

    #[allow(refining_impl_trait)]
    async fn write_all_async<'a>(&'a mut self, buf: &'a [u8]) -> Result<(), Self::Error> {
        self.file.write_all(buf).await.map(|_| ())
    }
}

#[derive(Parser)]
#[command(version, about)]
struct Args {
    device: PathBuf,
    image: PathBuf,
    #[arg(short, long)]
    baudrate: Option<u32>,
}

fn watch(pics: Arc<FSTagDB>) {
    tokio::spawn(async move { pics.watcher().await });
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    let cli = Args::parse();
    // open the image & serial devices
    let tag_db = Arc::new(FSTagDB::new(&cli.image)?);
    watch(tag_db.clone());
    let serial = Serial {
        file: tokio_serial::new(cli.device.to_string_lossy(), cli.baudrate.unwrap_or(115200))
            .open_native_async()
            .context("Opening serial port")?,
    };

    run_oepl_protocol(serial, tag_db.as_ref()).await?;
    Ok(())
}
