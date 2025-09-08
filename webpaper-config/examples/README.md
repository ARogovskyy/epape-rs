# `webpape-rs` config library & flasher

This crate provides a common library for the configuration of the `webpape-rs` project. It also contains a small flasher tool which allows you to flash a `webpape-rs` configuration to an ESP.

## Flashing a config

```sh
cargo run --release --example flash-config -- \
  --wifi-ssid 'MyWifi' \
  --wifi-password 'MyPassword' \
  --url 'http://example.com/epaper.bmp' \
  --image-refresh-secs 60 \
  --partition-table ../webpape-rs/partitions.csv
```

## TODOs

- Read partition table from ESP instead of requiring `--partition-table`
- Designate a specific name or subtype for our configuration instead of using `data/nvs`
- Maybe extract the config flasher into a separate tool ("webpaper-flasher") that can flash
  the main firmware & config and would not require the source code or compilation, only the binary.