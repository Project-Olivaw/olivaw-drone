# 04 Flashing our firmware

**Propellers off.** Flashing restarts the chip several times and you are about to run code that
has never run on this board.

The firmware in `firmware/drone-fw` builds for the ESP32-S3 (`xtensa-esp32s3-none-elf`) and
passes its host tests. It has never been flashed.

## Toolchain (once)

```sh
cargo install espup espflash
espup install                 # the Xtensa Rust toolchain; writes ~/export-esp.sh
```

## Save the stock firmware first

So Stage 0 can always be repeated. With the board on USB and no battery:

```sh
espflash board-info                                   # note the flash size it reports
espflash read-flash 0 <flash size> stock-firmware.bin # for example 0x400000 for 4 MB
```

Keep `stock-firmware.bin` outside the repository. To go back:
`espflash write-bin 0 stock-firmware.bin`.

## Build and flash

```sh
./scripts/flash.sh            # builds, flashes, opens the serial monitor
```

or by hand:

```sh
cd firmware/drone-fw
. ~/export-esp.sh
cargo build --release
espflash flash --chip esp32s3 --monitor ../target-xtensa/xtensa-esp32s3-none-elf/release/drone-fw
```

If the board does not enter download mode by itself, hold the BOOT button, tap RESET (or plug
USB in), release BOOT. Whether the clone's USB port is the chip's own USB or a USB-serial bridge
is `[measure]`; `espflash` handles both, and the log goes to whichever one is connected.

## What a healthy boot prints

```
olivaw-drone 0.1.0 on ESP-Drone clone (ESP32-S3)
PROPELLERS OFF unless this is a tethered or thrust test. Motors stay off until armed.
i2c: device at 0x68
i2c: 1 device(s) on SDA 11 / SCL 10
imu: MPU6050 at 0x68
wifi: access point 'olivaw-drone-xxxx' (password 'tethered1'), drone at 192.168.4.1:2391
control: 4 motors on LEDC (15000 Hz, 10 bit), off until armed
link: listening on UDP port 2391
```

This transcript is what the code is written to print, not a capture. Anything else: go to
[08](08-troubleshooting.md), then to [05](05-bring-up-props-off.md).

## What the firmware does and does not do

- It is an access point. Join `olivaw-drone-xxxx` from the laptop; the drone is `192.168.4.1`.
- It boots disarmed and stays disarmed until a ground station sends setpoints and an arm command,
  and the drone is level, still and calibrated.
- The control task feeds a hardware watchdog (250 ms). If the firmware hangs, the chip resets,
  the motor pins float and the gate pull-downs stop the motors.
- It has no height hold, no position hold, no logging to flash, and no free-flight ground station.
