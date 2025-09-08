#[cfg(feature = "std")]
use core::fmt::Display;

use open_enum::open_enum;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, TryFromBytes, transmute};

#[open_enum]
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
pub enum HwType {
    // The 'OG' tags in OEPL (mostly M2 tags)
    Solum154Ssd1619 = 0,
    Solum29Ssd1619 = 0x01,
    SolumM2Bwr29Uc8151 = 0x11,
    Solum42Ssd1619 = 0x02,
    SolumSegUk = 0xF0,
    SolumSegEu = 0xF1,
    // overflow
    SolumM2Bwr16 = 0x20,
    /// low temperature version of the 2.9 M2 tag
    SolumM2Bw29Lowtemp = 0x21,
    SolumM2Bwr27 = 0x22,
    SolumM2Bwr29 = 0x23,
    SolumM2Bwr42 = 0x24,
    SolumM2Bw16 = 0x25,
    SolumM2Bw75 = 0x26,
    SolumM2Bw29 = 0x27,
    SolumM3Bwr97 = 0x2E,
    SolumM3Bwr43 = 0x2F,
    // M3 Tags
    SolumM3Bwr16 = 0x30,
    SolumM3Bwy16 = 0x38,
    SolumM3Bwr22 = 0x31,
    SolumM3Bwy22 = 0x39,
    SolumM3Bwr26 = 0x32,
    SolumM3Bwy26 = 0x3A,
    /// the 'standard' SSD1619 version
    SolumM3Bwr29 = 0x33,
    SolumM3Bwy29 = 0x3B,
    SolumM3Bw29 = 0x40,
    SolumM3Bwr42 = 0x34,
    SolumM3Bwy42 = 0x3C,
    SolumM3Bwr58 = 0x41,
    SolumM3Bw58 = 0x42,
    SolumM3Bwr60 = 0x35,
    SolumM3Bwy60 = 0x3D,
    SolumM3Bwr75 = 0x36,
    SolumM3Bwy75 = 0x3E,
    SolumM3Bwr116 = 0x37,
    SolumM3Bwy116 = 0x3F,
    // The tags from oepl-definitions.h under "M3 Tags overflow" and some others
    // are left out since their values are used twice for some reason
    SolumM3PeghookBwr13 = 0x43,
    // Types using modchip
    ModchipHd150Bwr58 = 0x50,
    // Hanshow Nebular types
    HsNebularBwy35 = 0x60,
    HsNebularBwr35 = 0x61,
    HsNebularBw35 = 0x62,
    // Gicisky / PICKSMART BLE Types
    GiciBleEpd21Bw = 0xB0,
    GiciBleEpd21Bwr = 0xB1,
    GiciBleEpd29Bw = 0xB2,
    GiciBleEpd29Bwr = 0xB3,
    GiciBleEpdBw42 = 0xB4,
    GiciBleEpdBwr42 = 0xB5,
    GiciBleTftBw42 = 0xB6,
    GiciBleTftBwr42 = 0xB7,
    GiciBleEpdBw74 = 0xB8,
    GiciBleEpdBwr74 = 0xB9,
    GiciBleTft21Bw = 0xBA,
    GiciBleEpdBwr29Silabs = 0xBD,
    GiciBleUnknown = 0xBF,
    // Solum types - customer data byte 16 in M3 (nRF) UICR
    StypeSize029Bw = 0x4E,
    StypeSize042 = 0x46,
    StypeSize043 = 0x47,
    StypeSize058 = 0x63,
    StypeSize060 = 0x48,
    StypeSize075 = 0x4C,
    StypeSize097 = 0x64,
    StypeSize013 = 0x4D,
    // Various types
    AtcMiThermometer = 0xBE,
    ReservedTesting = 0xFE,
    SolumNodisplay = 0xFF,
    Esp32C6 = 0xC6,
    Bwry29 = 0xC0,
    Acep40 = 0xC1,
    Spectra73 = 0xC2,
}

#[derive(
    Copy, Clone, Debug, Default, PartialEq, Eq, Hash, IntoBytes, FromBytes, KnownLayout, Immutable,
)]
pub struct MACAddress([u8; 8]);

#[open_enum(allow_alias)]
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
pub enum CapabilityFlags {
    HasLed = 0x01,
    SupportsCompression = 0x02,
    SupportsCustomLuts = 0x04,
    AltLutSize = 0x08,
    HasExtPower = 0x10,
    HasWakeButton = 0x20,
    HasNfc = 0x40,
    NfcWake = 0x80,
    // FIXME in the C file this is 0x100 which is equal to 0 in u8, but it shouldn't be. Probably wrong in oepl-definitions.h?
    IsBle = 0x0,
}

#[open_enum(allow_alias)]
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
pub enum DataType {
    NoUpdate = 0,
    #[deprecated]
    ImgBmp = 2,
    FwUpdate = 3,
    /// always 1BPP
    #[deprecated]
    ImgDiff = 0x10,
    /// 2888 bytes for 1.54"  / 4736 2.9" / 15000 4.2"
    ImgRaw1Bpp = 0x20,
    /// 5776 bytes for 1.54"  / 9472 2.9" / 30000 4.2"
    ImgRaw2Bpp = 0x21,
    /// ACEP
    ImgRaw3Bpp = 0x22,
    /// Spectra
    ImgRaw4Bpp = 0x23,
    /// compressed format.
    /// [uint32_t uncompressed size][2 byte zlib header][zlib compressed image]
    /// image format: [uint8_t header length][uint16_t width][uint16_t height][uint8_t bpp (lower 4)][img data]
    ImgZlib = 0x30,
    /// G5 compressed 1BPP
    ImgG5 = 0x31,
    /// Segmented data for the UK Segmented display type (contained in availableData Reply)
    UkSegmented = 0x51,
    /// Segmented data for the EU/DE Segmented display type (contained in availableData Reply)
    EuSegmented = 0x52,
    /// raw memory content for the NT3H1101
    NfcRawContent = 0xA0,
    /// URL format for NT3H1101
    NfcUrlDirect = 0xA1,
    /// Config data for tag
    TagConfigData = 0xA8,
    /// Command for the tag to execute  (contained in availableData Reply)
    CommandData = 0xAF,
    /// Custom OTA updated LUT
    CustomLutOta = 0xB0,
    /// Used for showning the time and preparation for more data
    TimeRawData = 0xC0,
    /// Used to receive Display configurations to test
    ConfigDataTest = 0xC1,
    /// Used to receive Display configurations to save in flash an reboot
    ConfigDataSave = 0xC2,
}

#[open_enum]
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
pub enum Command {
    DoReboot = 0,
    DoScan = 1,
    DoResetSettings = 2,
    DoDeepsleep = 3,
    DoLedflash = 4,
    EraseEepromImages = 5,
    EnterSlideshowFast = 0x06,
    EnterSlideshowMedium = 0x07,
    EnterSlideshowSlow = 0x08,
    EnterSlideshowGlacial = 0x09,
    EnterNormalMode = 0x0F,
    EnterWaitRfWake = 0x20,
    GetBatteryVoltage = 0x21,
}

#[open_enum]
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
pub enum WakeupReason {
    Timed = 0,
    Gpio = 2,
    Nfc = 3,
    Button1 = 4,
    Button2 = 5,
    Rf = 0x0F,
    FailedOtaFw = 0xE0,
    Firstboot = 0xFC,
    NetworkScan = 0xFD,
    WdtReset = 0xFE,
}

#[open_enum]
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
pub enum EpdLut {
    Default = 0,
    NoRepeats = 1,
    FastNoReds = 2,
    Fast = 3,
    Ota = 0x10,
}

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(transparent)]
pub struct LQI(pub u8);

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(transparent)]
pub struct RSSI(pub i8);

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(transparent)]
pub struct Temperature(pub i8);

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(transparent)]
pub struct BatteryMV(pub i8);

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(C, packed)]
pub struct AvailableDataRequest {
    pub outer_checksum: u8,
    pub source_mac: MACAddress,
    pub inner_checksum: u8,
    pub last_packet_lqi: LQI,
    pub last_packet_rssi: RSSI,
    pub temperature: Temperature,
    pub battery_mv: BatteryMV,
    pub hw_type: HwType,
    pub wakeup_reason: WakeupReason,
}

impl AvailableDataRequest {
    pub const HEADER: &[u8; 4] = b"ADR>";
}

#[derive(Copy, Clone, Debug, Default, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(transparent)]
pub struct DataTypeArgument(pub u8);

impl From<EpdLut> for DataTypeArgument {
    fn from(value: EpdLut) -> Self {
        // using transmute! here instead of .0 has the advantage that it doesn't matter whether
        // it's an #[open_enum] or not
        transmute!(value)
    }
}

impl From<Command> for DataTypeArgument {
    fn from(value: Command) -> Self {
        transmute!(value)
    }
}

#[derive(Copy, Clone, Debug, Default, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(transparent)]
pub struct DataVer(pub [u8; 8]);

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, TryFromBytes, KnownLayout, Immutable)]
#[repr(C, packed)]
pub struct AvailDataInfo {
    /// Sum (with overflow) of the whole remaining data structure
    pub checksum: u8,
    /// MD5 (first half) of potential traffic
    pub data_ver: DataVer,
    pub data_size: u32,
    pub data_type: DataType,
    pub data_type_argument: DataTypeArgument,
    /// when should the tag check-in again? Measured in minutes
    pub next_check_in: u16,
    pub attempts_left: u16,
    pub target_mac: MACAddress,
}

impl AvailDataInfo {
    pub const SEND_DATA_AVAILABLE_HEADER: &[u8; 4] = b"SDA>";
    pub const CANCEL_TRANSFER_DATA_HEADER: &[u8; 4] = b"CXD>";
}

pub const BLOCK_SIZE: usize = 4096;
pub const BLOCK_XOR: u8 = 0xAA;

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(transparent)]
pub struct BlockID(pub u8);

#[cfg(feature = "std")]
impl Display for BlockID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl BlockID {
    pub fn slice_of(self, data: &[u8]) -> &[u8] {
        data.chunks(BLOCK_SIZE).nth(self.0.into()).unwrap_or(&[])
    }
}

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(C, packed)]
pub struct BlockRequest {
    pub checksum: u8,
    /// MD5 (first half) of potential traffic
    pub data_ver: DataVer,
    pub block_id: BlockID,
    pub src_mac: MACAddress,
}

impl BlockRequest {
    pub const HEADER: &[u8; 4] = b"RQB>";
}

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(C, packed)]
pub struct BlockHeader {
    pub length: u16,
    pub checksum: u16,
}

impl BlockHeader {
    pub const HEADER: &[u8; 3] = b">D>";
}

#[derive(Copy, Clone, Debug, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(C, packed)]
pub struct XferComplete {
    pub checksum: u8,
    pub src_mac: MACAddress,
}

#[cfg(feature = "std")]
impl Display for MACAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for b in self.0 {
            write!(f, "{:x}", b)?;
        }
        Ok(())
    }
}

impl XferComplete {
    pub const HEADER: &[u8; 4] = b"XFC>";
}

pub struct Acknowledgement<'a>(pub &'a [u8; 4]);

impl<'a> Acknowledgement<'a> {
    pub const ACK: &'static [u8; 4] = b"ACK>";
    pub const NO_ACK: &'static [u8; 4] = b"NOK>";
    pub const NO_QUESTION: &'static [u8; 4] = b"NOQ>";

    pub fn is_acked(self) -> Option<bool> {
        match self.0 {
            Self::ACK => Some(true),
            Self::NO_ACK | Self::NO_QUESTION => Some(false),
            _ => None,
        }
    }
}
