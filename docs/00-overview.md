# 00 Overview

**Status: designed and simulated, not built.** The kit is in transit and has no battery yet.
Read every number here as a plan to be checked, not a result.

## The idea

A micro quadcopter is the smallest machine where estimation, control and safety all have to be
right at once, and where being wrong is loud. This project uses a cheap kit to learn that in two
stages.

**Stage 0: the kit, as sold.** Assemble it, add the printed cage, flash nothing (or Espressif's
firmware if the clone arrives blank), and fly it with their phone app. The goal is a baseline:
the hardware works, the motors turn the right way, the battery lasts some minutes, you have
flown it. [02](02-stock-firmware-first-flight.md).

**Stage 1: our flight controller.** Written in Rust, from the equations up:

```
 IMU 500 Hz -> gyro bias -> Mahony estimator -> attitude
 sticks 50 Hz over UDP -> angle loop (P) -> rate loop (PID) -> torque -> mixer -> thrust curve -> PWM
                                  supervisor: arming, link watchdog, tilt limit, failsafe ramp
```

It is built in this order, and each step has to pass before the next:

1. **Paper.** [`derivations/`](derivations/): dynamics, mixer, estimator, PID design.
2. **Simulator.** [`09`](09-simulation.md): a rigid-body model from `params.toml`; the gains are
   computed from it; the firmware's own core flies the model in closed-loop tests.
3. **Bench, propellers off.** [`05`](05-bring-up-props-off.md): every pin of the clone checked.
4. **Thrust stand.** [`06`](06-tuning.md): the real motor constants replace the guesses.
5. **Tether rig.** [`03`](03-tether-rig.md): one axis, on bearings, throttle capped below hover.
6. Free flight: not in this repository. See the gate below.

## The gate before free flight

Our firmware does not fly free until all of this is true, on the real drone, with evidence
(a video and the telemetry log):

- every row of the bring-up table in [05](05-bring-up-props-off.md) is filled in;
- `params.toml` holds measured thrust, mass and motor time constant, and `./scripts/verify.sh`
  is green with them;
- on the rig, roll and then pitch hold level, follow a 10 degree step and recover from a tap,
  for a whole battery, with no oscillation;
- stop, link loss, tilt cut-off and the switch lead were each tested on the rig.

The roadmap adds a stricter failsafe budget for the later 5-inch drone (under 100 ms). This
micro drone uses a 200 ms link timeout because its link is Wi-Fi at 50 Hz; that is stated here so
nobody copies the number to the bigger machine.

## What is known and what is not

| Known (from Espressif's published design) | Not known until the kit is on the table |
| --- | --- |
| Pin profile used by their ESP32-S3 build | Whether the clone keeps it |
| Motor order, directions and propeller types | Whether the kit's motors and props match |
| Battery header: 2-pin PH 2.0, one cell | Header polarity on the clone, space for the pack |
| IMU: MPU-6050 at 0x68 | Which chip the clone carries, and how it is turned |
| Their firmware, app and Wi-Fi defaults | Whether the clone ships flashed, and with what |
| | Mass, thrust, motor time constant, drag: everything `[measure]` |
