use epape_rs::protocol::DataVer;
use esp_hal::rom::md5;

// with nightly compiler, replace with StaticCell's macro
macro_rules! mk_static {
    ($t:ty,$val:expr) => {{
        static STATIC_CELL: static_cell::StaticCell<$t> = static_cell::StaticCell::new();
        #[deny(unused_attributes)]
        let x = STATIC_CELL.uninit().write(($val));
        x
    }};
}

pub trait DataVerExt {
    fn compute(data: &[u8]) -> Self;
    fn into_u64(self) -> u64;
}

impl DataVerExt for DataVer {
    fn into_u64(self) -> u64 {
        u64::from_be_bytes(self.0)
    }
    fn compute(data: &[u8]) -> Self {
        let data_ver: [u8; 8] = md5::compute(data)[..8].try_into().unwrap();
        DataVer(data_ver)
    }
}
