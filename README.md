# Remote Controller for RTU Relays
Control up to 16 coils across two RTU relay modules using Embassy Rust on a Raspberry RP2350 with an matrix keyboard, RS485 transceiver and step-down module.

<img src="case.webp">

## build & flash
1. unplug power
2. press the button on the RP2350 and plug-in power
3. flash with: `cargo run --release`

Access logs via USB: `minicom -D /dev/ttyUSB0`
Press `R` to reboot into bootloader mode for firmware updates without pressing the button.
