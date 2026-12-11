# Firmware

Rust, `no_std`. **Compiled and host-tested; never flashed.** The guide for the real board starts
at [`docs/04-flashing.md`](../docs/04-flashing.md).

| Crate | Runs on | What |
| --- | --- | --- |
| `drone-params` | both | constants generated from `hardware/params.toml` (`cd sim && uv run drone codegen`). Do not edit |
| `drone-control` | both | quaternion maths, Mahony estimator, PID, cascade, thrust curve, mixer |
| `drone-proto` | both | the UDP frames ([`docs/protocol.md`](../docs/protocol.md)), tested against `fixtures/proto.json` |
| `drone-imu` | both | MPU-6050 family driver over `embedded-hal-async`, counts to body-frame units |
| `drone-core` | both | the flight controller with no hardware in it: `Core::tick` and `Core::handle_frame`. Arming, failsafe, telemetry |
| `drone-sitl` | host | `drone-core` behind stdin/stdout, for the simulator |
| `drone-board` | ESP32-S3 | pin map, four LEDC motor channels, I2C, LEDs, battery ADC, watchdog |
| `drone-fw` | ESP32-S3 | Embassy tasks: control at 500 Hz, Wi-Fi access point, DHCP, UDP link, LEDs |

The first six are a Cargo workspace built for the host. `drone-board` and `drone-fw` are outside
it (their own `rust-toolchain.toml` selects the `esp` toolchain) and build into `target-xtensa/`.

## The safety contract

[`drone-core/tests/safety.rs`](drone-core/tests/safety.rs). Safe means all four motors at zero
duty. The tests, never to be weakened:

- boots disarmed with the motors off, whatever the ground station sends;
- arming is refused until: calibrated, IMU healthy, battery not low, setpoints arriving,
  throttle low, level, still;
- stop works from every state and takes effect before the next tick;
- no setpoint for 200 ms: level, ramp the thrust to zero over 0.8 s, disarm. The link coming
  back does not cancel it and does not re-arm;
- tilt past 65 degrees, or the IMU lost: motors off;
- a motor test only runs disarmed, on the motors asked for, and ends by itself;
- damaged or forged frames do nothing; duties never leave 0 to 1000.

Outside the core, `drone-fw` feeds a hardware watchdog from the control loop, because the PWM
peripheral keeps its last duty if the CPU stops.

## Commands

```sh
cargo test                                   # host: every crate
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
cd drone-fw && . ~/export-esp.sh && cargo build --release && cargo clippy --release -- -D warnings
```

## Versions

The esp-* crates are pinned exactly and move together, the same set as `lazaro`: esp-hal 1.2.2,
esp-rtos 0.4.0, esp-radio 1.0.0-beta.1, embassy-net 0.9.1. The ESP32-S3 needs the `esp32s3`
feature on each and the `xtensa-esp32s3-none-elf` target. esp-hal's default feature
`float-save-restore` stays on: the control loop uses the S3's floating-point unit, and its
registers must survive the radio's interrupts.
