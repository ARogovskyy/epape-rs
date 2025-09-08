#![no_std]

#[cfg(feature = "std")]
extern crate std;

pub mod protocol;
pub mod tags;
#[macro_use]
mod util;

use core::fmt::Debug;

#[cfg(feature = "embedded-io")]
use embedded_io_async::ErrorType;
use l0g::{error, trace, warn};
use thiserror::Error;
use zerocopy::transmute_ref;

use crate::{
    protocol::{
        Acknowledgement, AvailDataInfo, AvailableDataRequest, BLOCK_SIZE, BLOCK_XOR, BlockHeader,
        BlockID, BlockRequest, XferComplete,
    },
    tags::TagDB,
    util::Checksum,
};

#[derive(Error, Debug)]
pub enum OEPLError<IOErrType> {
    #[error("IO error")]
    IO(#[from] IOErrType),
    #[error("No data available for tag")]
    HadNoData,
    #[error("Requested Block was out of range")]
    RequestedBlockOutOfRange { data_len: usize, block_id: BlockID },
    #[error("Wrong Checksum")]
    WrongChecksum,
}

// When trait aliases (or some universal AsyncRead/AsyncWrite) are stabilized, this becomes much easier
pub trait ExactIOAdapter {
    type Error: Debug;
    #[must_use]
    fn read_exact_async<'a>(
        &'a mut self,
        buf: &'a mut [u8],
    ) -> impl IntoFuture<Output = Result<(), Self::Error>>;
    #[must_use]
    fn write_all_async<'a>(
        &'a mut self,
        buf: &'a [u8],
    ) -> impl IntoFuture<Output = Result<(), Self::Error>> + 'a;
}
#[cfg(feature = "futures")]
impl<T: Unpin + futures_io::AsyncRead + futures_io::AsyncWrite> ExactIOAdapter for T {
    type Error = futures_io::Error;

    fn read_exact_async<'a>(
        &'a mut self,
        buf: &'a mut [u8],
    ) -> impl IntoFuture<Output = Result<(), Self::Error>> {
        futures_util::io::AsyncReadExt::read_exact(self, buf)
    }

    fn write_all_async<'a>(
        &'a mut self,
        buf: &'a [u8],
    ) -> impl IntoFuture<Output = Result<(), Self::Error>> {
        futures_util::io::AsyncWriteExt::write_all(self, buf)
    }
}

#[cfg(feature = "embedded-io")]
impl<T: embedded_io_async::Read + embedded_io_async::Write> ExactIOAdapter for T {
    // We slightly abuse here ReadExactError because it is a superset of ErrorType::Error
    type Error = embedded_io_async::ReadExactError<<Self as ErrorType>::Error>;

    fn read_exact_async<'a>(
        &'a mut self,
        buf: &'a mut [u8],
    ) -> impl IntoFuture<Output = Result<(), Self::Error>> {
        embedded_io_async::Read::read_exact(self, buf)
    }

    #[allow(refining_impl_trait)]
    async fn write_all_async(&mut self, buf: &[u8]) -> Result<(), Self::Error> {
        embedded_io_async::Write::write_all(self, buf)
            .await
            .map_err(embedded_io_async::ReadExactError::Other)
    }
}

async fn scan_until<IO: ExactIOAdapter, TOut>(
    io: &mut IO,
    predicate: impl Fn(&[u8; 4]) -> Option<TOut>,
) -> Result<([u8; 4], TOut), OEPLError<IO::Error>> {
    let mut header: [u8; 4] = [0; 4];
    let mut newchar: [u8; 1] = [0];
    loop {
        if let Some(res) = predicate(&header) {
            return Ok((header, res));
        }
        io.read_exact_async(&mut newchar).await?;
        header[0] = header[1];
        header[1] = header[2];
        header[2] = header[3];
        header[3] = newchar[0];
    }
}

async fn wait_ack<IO: ExactIOAdapter>(io: &mut IO) -> Result<bool, OEPLError<IO::Error>> {
    Ok(scan_until(io, |hdr| Acknowledgement(hdr).is_acked())
        .await?
        .1)
}

fn construct_block<E>(
    full_data: &[u8],
    block_id: BlockID,
    block_padded: &mut [u8],
) -> Result<(), OEPLError<E>> {
    let block = block_id.slice_of(full_data);
    if block.is_empty() {
        // index out of range
        return Err(OEPLError::RequestedBlockOutOfRange {
            data_len: full_data.len(),
            block_id,
        });
    }
    let block_header = BlockHeader {
        checksum: block.iter().checksum(),
        // block is guaranteed to be at most BLOCK_SIZE in length
        length: block.len().try_into().unwrap(),
    };
    // copy the block because we want to XOR and pad it
    // we'll do the same thing as the OEPL ESP firmware and pad it
    // such that after XORing the padding ends up as 0xFF
    // thus, block_padded will consist of
    // XOR([length (2 bytes)][checksum (2)][block_data (length)][padding (4096-length)], BLOCK_XOR)
    // and the final packet will be ">D>[block_padded]"
    let block_header: &[u8; size_of::<BlockHeader>()] = transmute_ref!(&block_header);
    block_padded[..size_of::<BlockHeader>()].copy_from_slice(block_header);
    block_padded[size_of::<BlockHeader>()..size_of::<BlockHeader>() + block.len()]
        .copy_from_slice(block);
    for b in block_padded.iter_mut() {
        *b ^= BLOCK_XOR;
    }

    Ok(())
}

async fn oepl_communicate<IO: ExactIOAdapter>(
    io: &mut IO,
    tag_db: &impl TagDB,
) -> Result<(), OEPLError<IO::Error>> {
    let header: [u8; 4] = scan_until(io, |hdr| {
        matches!(
            hdr,
            AvailableDataRequest::HEADER | XferComplete::HEADER | BlockRequest::HEADER
        )
        .then_some(())
    })
    .await?
    .0;

    trace!("Received header {:?}", &header);

    if header == *AvailableDataRequest::HEADER {
        let mut buf: [u8; size_of::<AvailableDataRequest>()] =
            [0; size_of::<AvailableDataRequest>()];
        io.read_exact_async(&mut buf).await?;
        let adr: &AvailableDataRequest = transmute_ref!(&buf);
        if adr.outer_checksum != buf[1..].iter().checksum() {
            error!(
                "ADR outer checksum wrong: expected {} but got {}",
                adr.outer_checksum,
                buf[1..].iter().checksum::<u8>()
            );
            return Err(OEPLError::WrongChecksum);
        }

        let data = tag_db.get_next_data_for_tag(adr);

        let mut response: AvailDataInfo = AvailDataInfo {
            checksum: 0,
            data_ver: data.data_ver,
            data_size: data.data_size,
            data_type: data.data_type,
            data_type_argument: data.data_type_argument,
            next_check_in: 0,
            attempts_left: 60 * 24,
            target_mac: adr.source_mac,
        };

        response.checksum = checksum_from_offset!(AvailDataInfo, response, 1);

        io.write_all_async(AvailDataInfo::SEND_DATA_AVAILABLE_HEADER)
            .await?;

        let response_buf: &[u8; size_of::<AvailDataInfo>()] = transmute_ref!(&response);

        io.write_all_async(response_buf).await?;
    }
    if header == *XferComplete::HEADER {
        let mut buf: [u8; size_of::<XferComplete>()] = [0; size_of::<XferComplete>()];
        io.read_exact_async(&mut buf).await?;
        let xfc: &XferComplete = transmute_ref!(&buf);
        if xfc.checksum != buf[1..].iter().checksum() {
            error!(
                "XFC checksum wrong: expected {} but got {}",
                xfc.checksum,
                buf[1..].iter().checksum::<u8>()
            );
            return Err(OEPLError::WrongChecksum);
        } else {
            tag_db.notify_transfer_complete(xfc);
        }
    }
    if header == *BlockRequest::HEADER {
        let mut buf: [u8; size_of::<BlockRequest>()] = [0; size_of::<BlockRequest>()];
        io.read_exact_async(&mut buf).await?;
        let rqb: &BlockRequest = transmute_ref!(&buf);
        if rqb.checksum != buf[1..].iter().checksum() {
            error!(
                "RQB checksum wrong: expected {} but got {}",
                rqb.checksum,
                buf[1..].iter().checksum::<u8>()
            );
            return Err(OEPLError::WrongChecksum);
        }
        let mut block_padded = [0xFF ^ BLOCK_XOR; size_of::<BlockHeader>() + BLOCK_SIZE];
        let res = tag_db
            .get_data_content(rqb)
            .ok_or(OEPLError::<IO::Error>::HadNoData)
            .and_then(|data| construct_block(&data, rqb.block_id, &mut block_padded));
        if let Err(e) = res {
            io.write_all_async(AvailDataInfo::CANCEL_TRANSFER_DATA_HEADER)
                .await?;
            return Err(e);
        }

        // TODO: maybe cancel block transfer (CXD>) if something goes wrong

        io.write_all_async(BlockHeader::HEADER).await?;

        if wait_ack(io).await? {
            io.write_all_async(&block_padded).await?;
        }
    }
    Ok(())
}

pub async fn run_oepl_protocol<IO: ExactIOAdapter>(
    mut io: IO,
    tag_db: &impl TagDB,
) -> Result<(), OEPLError<IO::Error>> {
    loop {
        #[allow(unused_variables)]
        if let Err(err) = oepl_communicate(&mut io, tag_db).await {
            // expecting UART communication noise to be common, so warn instead of error
            warn!("Error in OEPL communication: {}", err);
        }
    }
}
