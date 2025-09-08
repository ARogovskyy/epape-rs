use defmt::{error, info};
use embassy_sync::lazy_lock::LazyLock;
use embedded_storage::nor_flash::ReadNorFlash;
use esp_bootloader_esp_idf::partitions;
use esp_storage::FlashStorage;
use webpaper_config::ConfigNVSState;
use zerocopy::transmute;

static CURRENT_CONFIG: LazyLock<Option<webpaper_config::Config>> = LazyLock::new(init_config);

pub struct ConfigError;

pub fn expect_config() -> &'static webpaper_config::Config {
    CURRENT_CONFIG
        .get()
        .as_ref()
        .expect("Should not call config() if init() returned an error")
}

pub fn init() -> Result<(), ConfigError> {
    CURRENT_CONFIG.get().as_ref().map(|_| ()).ok_or(ConfigError)
}

fn init_config() -> Option<webpaper_config::Config> {
    let mut flash = FlashStorage::new();
    info!("Flash size = {}", flash.capacity());

    let mut pt_mem = [0u8; partitions::PARTITION_TABLE_MAX_LEN];
    let pt = partitions::read_partition_table(&mut flash, &mut pt_mem).unwrap();

    let nvs = pt
        .find_partition(partitions::PartitionType::Data(
            partitions::DataPartitionSubType::Nvs,
        ))
        .unwrap()
        .unwrap();
    let mut nvs_partition = nvs.as_embedded_storage(&mut flash);
    info!("NVS partition size = {}", nvs_partition.capacity());

    let mut buf: [u8; size_of::<ConfigNVSState>()] = [0; size_of::<ConfigNVSState>()];
    nvs_partition.read(0, &mut buf).unwrap();
    let config_on_nvs: ConfigNVSState = transmute!(buf);

    if config_on_nvs.has_written_custom_config() {
        // use the config that we have previously saved to NVS
        if let Ok(config) = config_on_nvs.deserialize() {
            info!("Found previous config on NVS, using it!");
            Some(config)
        } else {
            error!("Found previous config on NVS, but it is corrupted. Please reflash it.");
            None
        }
    } else {
        error!("No config found on NVS. Use webpaper-config-flasher to flash it");
        None
    }
}
