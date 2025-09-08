use std::path::PathBuf;

use clap::Parser;
use espflash::cli::config::Config as EspflashCliConfig;
use espflash::cli::{ConnectArgs, EspflashProgress, connect, print_board_info};
use espflash::flasher::parse_partition_table;
use miette::{bail, miette};
use webpaper_config::ConfigNVSState;
use zerocopy::transmute;

#[derive(Parser)]
pub struct Cli {
    #[clap(flatten)]
    config_to_flash: webpaper_config::Config,
    #[clap(flatten)]
    connect_args: ConnectArgs,
    #[arg(long)]
    partition_table: PathBuf,
}

fn main() -> miette::Result<()> {
    // the cli config & the on-disk toml config
    let cli = Cli::parse();
    let espflash_config = EspflashCliConfig::load()?;
    // find the NVS partition
    let table = parse_partition_table(&cli.partition_table)?;
    let nvs = table
        .find_by_subtype(
            esp_idf_part::Type::Data,
            esp_idf_part::SubType::Data(esp_idf_part::DataType::Nvs),
        )
        .ok_or(miette!("No NVS partition found to write the config to"))?;

    // our config to write
    let config_on_nvs = ConfigNVSState::from(cli.config_to_flash);
    let buf: [u8; size_of::<ConfigNVSState>()] = transmute!(config_on_nvs);

    if !(u32::try_from(buf.len()).is_ok_and(|bufsize| bufsize <= nvs.size())) {
        bail!("The config buffer is larger than the NVS partition");
    }

    let mut flasher = connect(&cli.connect_args, &espflash_config, false, false)?;
    print_board_info(&mut flasher)?;

    flasher.write_bin_to_flash(nvs.offset(), &buf, Some(&mut EspflashProgress::default()))?;

    Ok(())
}
