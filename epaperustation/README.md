# EPaperStation for EPaper Rustaceans

This is a small demo for the `epape-rs` library, where the "user" (aka the one giving the image to the tag) is not an ESP32-S3, but your PC / laptop / raspberry / etc.

The result similar to the original [EPaperStation](https://github.com/danielkucera/epaper-station/) project or the [PyStation implementation in OEPL](https://github.com/OpenEPaperLink/Radio_AP_Other/tree/main/cc2531_OEPL/OpenEPaperLink-PyStation).

1. Connect an ESP32-C6 with the OEPL antenna firmware via its *secondary* UART to your PC.
   - Note that in the default configuration, the onboard USB is connected to the *primary* UART, serving output & logs. Thus, we can't just connect via USB. The secondary UART is exposed only via pins, so you might need an additional USB to UART converter.
   - It is possible to modify the antenna firmware to use the primary UART (and thus be able to be connected via USB) for its antenna communication. In turn, debug output & logs should be turned off or redirected to the JTAG USB port. However, at present, this requires modifications in the antenna firmware source code.
2. Run `epaperustation` and pass the image & `/dev` device path to the secondary UART of the C6.
3. ???
4. Profit.