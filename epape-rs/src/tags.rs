use core::ops::Deref;

use crate::protocol::{
    AvailableDataRequest, BlockRequest, Command, DataType, DataTypeArgument, DataVer, XferComplete,
};

pub const DEFAULT_ATTEMPTS_LEFT: u16 = 10;

pub struct TagDataInfo {
    pub data_ver: DataVer,
    pub data_size: u32,
    pub data_type: DataType,
    pub data_type_argument: DataTypeArgument,
    pub next_check_in: u16,
    pub attempts_left: u16,
}

impl TagDataInfo {
    pub fn from_command(value: Command, next_check_in_minutes: u16) -> Self {
        TagDataInfo {
            data_ver: DataVer::default(),
            data_size: 0,
            data_type: DataType::CommandData,
            data_type_argument: value.into(),
            next_check_in: next_check_in_minutes,
            attempts_left: DEFAULT_ATTEMPTS_LEFT,
        }
    }

    pub fn no_update(next_check_in_minutes: u16) -> Self {
        TagDataInfo {
            data_ver: DataVer::default(),
            data_size: 0,
            data_type: DataType::NoUpdate,
            data_type_argument: DataTypeArgument::default(),
            next_check_in: next_check_in_minutes,
            attempts_left: DEFAULT_ATTEMPTS_LEFT,
        }
    }
}

pub trait TagDB {
    fn get_next_data_for_tag(&self, adr: &AvailableDataRequest) -> TagDataInfo;
    fn get_data_content<'a>(
        &'a self,
        block_req: &BlockRequest,
    ) -> Option<impl Deref<Target = [u8]> + 'a>;
    fn notify_transfer_complete(&self, xfc: &XferComplete);
}
