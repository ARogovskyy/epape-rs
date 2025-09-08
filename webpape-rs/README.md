# OEPL compatible firmware for ESP32-S3

`webpape-rs` is a firmware for an ESP32-S3 (but will probably work with pretty much any ESP with some changes) that
    - connects to a predefined wifi
    - fetches an image from a predefined URL
    - sends that image via UART to an ESP32-C6 running the [OpenEPaperLink Antenna firmware](https://github.com/OpenEPaperLink/OpenEPaperLink/tree/master/binaries/ESP32-C6)

## Using / Developing

Follow the instructions in the [Rust on ESP book](https://docs.espressif.com/projects/rust/book/installation/index.html) to set up a development environment. Follow the "RISC-V and Xtensa targets" and the `no_std` route.

The simplest way is probably to use the docker images, like `espressif/idf-rust:all_1.87.0.0`.

Flash with `cargo run` or `cargo run --release`. Start the serial monitor without flashing with `just monitor` or `just monitor release` (depending on whether you have the debug or release version flashed).

Separately from the main firmware, you will also need to flash the config, else the firmware will refuse to start. The `webpaper-config` directory contains a small tool (`flash-config`; see its [`Justfile`](../webpaper-config/Justfile)) to flash configuration to an ESP32-S3 running `webpape-rs`. The configuration contains data like the wifi SSID & password and the URL to fetch images from. To run it, from the `webpaper-config` directory, run:
- If you have Just installed:
`just flash-config`
- Else: the command in the Justfile