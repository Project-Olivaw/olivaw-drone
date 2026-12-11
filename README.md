# Olivaw Drone

> A palm-sized ESP32-S3 quadcopter kit, flown first with its stock firmware and then used as the
> bench for a flight controller written from scratch in Rust: derived on paper, designed against a
> simulator, and held by a printed one-axis rig before it is ever allowed to fly free.

![The drone in its cage on the tether rig](docs/manual/img/hero.png)

Part of [Project Olivaw](https://github.com/Project-Olivaw).
**Status: Designed and simulated. Not built yet.** The kit was ordered on 7 December 2026 and is
in transit; no battery has been bought. Nothing in this repository has touched hardware: the CAD
was never printed, the firmware compiles and passes its host tests but was never flashed, and
every number that depends on the real kit is marked `[measure]` in
[`hardware/params.toml`](hardware/params.toml). The pictures are renders of the CAD model.

## What it is

- **Stage 0: fly the kit as sold.** The kit is a clone of Espressif's open-source
  [ESP-Drone](https://github.com/espressif/esp-drone): the circuit board is the frame, four
  brushed coreless motors hang on MOSFETs, an MPU-6050 class IMU sits on I2C. Stage 0 assembles it,
  adds a printed propeller cage, and flies it with Espressif's firmware and phone app. This
  repository documents that; it does not copy their code.
- **Stage 1: our own flight controller, on a tether.** A `no_std` Rust firmware: Mahony attitude
  estimator, cascaded angle and rate PID, an X-quad mixer that handles saturation, and an arming
  and failsafe state machine. It is developed against a rigid-body simulator that runs the
  firmware's own core in the loop, and then on a printed rig that lets the drone roll on two
  bearings and nothing else.

Free flight with our firmware is **not** part of this repository. It comes after the tethered
bench passes, and that is a decision for a person with the drone on the table.

## The safety rules

1. Fly the stock firmware first. It tells you the kit works before your own code is a suspect.
2. Propellers off for every firmware test that is not a thrust test.
3. Our flight controller never flies free before it passes the tethered bench.
4. A way to cut the power that does not depend on the code under test: the switch lead on the
   battery ([`docs/07-safety.md`](docs/07-safety.md)).

## Building one

**[Assembly manual](docs/manual/README.md)**
([PDF](docs/manual/olivaw-drone-assembly-manual.pdf)): the kit, the cage and the rig, every step
with a picture. **[Tutorial video](video/README.md)** as a Remotion project.

The guide, in order:

| | |
| --- | --- |
| [00 Overview](docs/00-overview.md) | The plan, the two stages, what is and is not known |
| [01 Parts](docs/01-parts.md) | What is in the kit, what to print, what to buy |
| [02 Stock firmware, first flight](docs/02-stock-firmware-first-flight.md) | Stage 0 |
| [03 The tether rig](docs/03-tether-rig.md) | What it is for and how to use it |
| [04 Flashing](docs/04-flashing.md) | Toolchain, build, flash, and how to go back to stock |
| [05 Bring-up, propellers off](docs/05-bring-up-props-off.md) | Check every pin of the clone |
| [06 Tuning](docs/06-tuning.md) | Thrust stand, rig tests, what to change and where |
| [07 Safety and regulation](docs/07-safety.md) | The disarm path, LiPo care, Colombia |
| [08 Troubleshooting](docs/08-troubleshooting.md) | Symptoms and causes |
| [09 Simulation](docs/09-simulation.md) | The model, the design, the firmware in the loop |
| [Protocol](docs/protocol.md) | The UDP frames |
| [Derivations](docs/derivations/) | Dynamics, mixer, estimator, PID design, by hand |
| [Papers](docs/papers/README.md) | What to read next |

## Where things are

| Path | What |
| --- | --- |
| [`hardware/params.toml`](hardware/params.toml) | Every dimension and constant, one source of truth |
| [`hardware/bom.md`](hardware/bom.md) | Parts: in transit, owned, to print, to buy |
| [`hardware/cad/`](hardware/cad/) | CadQuery model: cage, rig, reference drone; STEP, STL, [report](hardware/cad/CAD_REPORT.md) |
| [`hardware/schematics/`](hardware/schematics/) | Motor layout and wiring pictures, generated |
| [`firmware/`](firmware/README.md) | Rust workspace: host-tested core, board crate, ESP32-S3 binary |
| [`sim/`](sim/README.md) | Python: model, controller design, closed-loop tests, bench ground station |
| [`fixtures/`](fixtures/) | Golden frames and mixer cases both languages test against |
| [`docs/manual/`](docs/manual/README.md) | Assembly manual and the scripts that draw it |
| [`video/`](video/README.md) | The tutorial video |
| [`scripts/verify.sh`](scripts/verify.sh) | Every check that needs no hardware |

## Check everything

```sh
./scripts/verify.sh          # generated files, sim tests, firmware tests, ESP32-S3 build, CAD
```

## License

MIT for everything in this repository. Espressif's ESP-Drone firmware is GPL-3.0 and is not
included here.

## Author

Juan Manuel Young Hoyos · [@Youngermaster](https://github.com/Youngermaster)
