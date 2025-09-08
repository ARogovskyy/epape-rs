#![no_std]

#[cfg(feature = "clap")]
extern crate std;

use serde::{Deserialize, Serialize};
#[cfg(feature = "clap")]
use std::string::String;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

#[cfg_attr(feature = "defmt", derive(Format))]
#[cfg_attr(feature = "clap", derive(clap::Parser))]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Config {
    // upper limits according to the wifi specs
    /// The wifi SSID (at most 32 bytes)
    #[cfg_attr(feature = "clap", arg(long, value_parser = fixed_length_string_parser::<32>))]
    pub wifi_ssid: heapless::String<32>,
    /// The wifi password for the WPA2-personal authentication (at most 64 bytes)
    #[cfg_attr(feature = "clap", arg(long, value_parser = fixed_length_string_parser::<64>))]
    pub wifi_password: heapless::String<64>,
    /// The url the ESP should periodically request the image from.
    #[cfg_attr(feature = "clap", arg(long, value_parser = fixed_length_string_parser::<512>))]
    pub url: heapless::String<512>,
    /// How many seconds to wait between each HTTP request for a new tag image
    #[cfg_attr(feature = "clap", arg(long, default_value_t = 10, value_parser = clap::value_parser!(u64)))]
    pub image_refresh_secs: u64,
}

#[cfg(feature = "clap")]
fn fixed_length_string_parser<const N: usize>(
    s: &str,
) -> Result<heapless::String<N>, std::string::String> {
    use core::str::FromStr;

    heapless::String::<N>::from_str(s)
        .map_err(|_| std::format!("Argument too long, expected maximum size of {}", N))
}

pub const HAS_WRITTEN_CUSTOM_CONFIG_TRUE: u8 = 0xAA;

#[cfg_attr(feature = "defmt", derive(Format))]
#[derive(Debug, Clone, PartialEq, IntoBytes, FromBytes, KnownLayout, Immutable)]
#[repr(align(32))]
pub struct ConfigNVSState {
    pub has_written_custom_config: [u8; 32],
    // TODO: as soon as we get postcard 2.0, replace 1024 by postcard's compile-time MAX-SIZE
    pub serialized_config: [u8; 1024],
}

impl ConfigNVSState {
    pub fn has_written_custom_config(&self) -> bool {
        self.has_written_custom_config[0] == HAS_WRITTEN_CUSTOM_CONFIG_TRUE
    }
    pub fn set_written_custom_config(&mut self) {
        self.has_written_custom_config[0] = HAS_WRITTEN_CUSTOM_CONFIG_TRUE
    }
    pub fn deserialize(self) -> Result<Config, postcard::Error> {
        postcard::from_bytes(&self.serialized_config)
    }
}

impl From<Config> for ConfigNVSState {
    fn from(config: Config) -> Self {
        let mut has_written_custom_config = [0; 32];
        has_written_custom_config[0] = HAS_WRITTEN_CUSTOM_CONFIG_TRUE;
        let mut serialized_config: [u8; 1024] = [0; 1024];
        // this should never fail unless 1024 is not large enough (which it is)
        postcard::to_slice(&config, &mut serialized_config).unwrap();
        Self {
            has_written_custom_config,
            serialized_config,
        }
    }
}
