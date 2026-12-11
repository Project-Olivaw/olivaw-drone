# 05 Bring-up, propellers off

The pin map in `hardware/params.toml` is Espressif's. The kit is a clone, and a clone can move
pins, swap the IMU, or turn it on the board. This page checks each assumption with the
propellers **off**. Fill in the last column; do not continue past a row that fails.

Tools: multimeter, the laptop on the drone's Wi-Fi, a charged battery on the switch lead.

## A. With no power: continuity

Find the ESP32-S3 module's pin numbers from its datasheet and probe from the module pad to the
part. Do this with a continuity tester, board unpowered.

| # | Check | Expected (Espressif) | On this board |
| --- | --- | --- | --- |
| A1 | Battery header: which pin goes to board ground | marked + and - on the silk | `[measure]` |
| A2 | Gate resistor of the front-right MOSFET goes to | GPIO 5 (M1) | `[measure]` |
| A3 | Back-right MOSFET gate | GPIO 6 (M2) | `[measure]` |
| A4 | Back-left MOSFET gate | GPIO 3 (M3) | `[measure]` |
| A5 | Front-left MOSFET gate | GPIO 4 (M4) | `[measure]` |
| A6 | Each gate to ground | about 10 kilohm | `[measure]` |
| A7 | IMU SDA and SCL | GPIO 11 and GPIO 10 | `[measure]` |
| A8 | Battery divider mid-point | GPIO 2, two equal resistors | `[measure]` |
| A9 | LEDs | red GPIO 8, green GPIO 9, blue GPIO 7 | `[measure]` |
| A10 | Motor positive pads to battery + | direct, no switch | `[measure]` |

If a pin differs: change `[pins]` in `params.toml`, run `cd sim && uv run drone codegen`, and
change the matching `p.GPIOn` in `firmware/drone-board/src/board.rs` (the compile-time asserts
there will refuse to build until both agree).

## B. USB only, no battery

Flash ([04](04-flashing.md)) and read the log.

| # | Check | Expected | Result |
| --- | --- | --- | --- |
| B1 | `i2c: device at 0x..` | one device at 0x68 | `[measure]` |
| B2 | `imu: ... at 0x68` | MPU6050 (0x70, 0x71 or 0x73 are sister chips the driver also accepts) | `[measure]` |
| B3 | Wi-Fi network `olivaw-drone-xxxx` appears | yes | `[measure]` |
| B4 | `uv run drone gcs monitor` prints telemetry | state `calibrating`, then `disarmed` | `[measure]` |
| B5 | Battery reads | 0 mV (nothing connected) | `[measure]` |
| B6 | LEDs | blue blinks slowly when disarmed; green on while the monitor runs | `[measure]` |
| B7 | `control: worst period` in the log after 30 s | close to 2000 us; a few hundred more is fine, several thousand is not | `[measure]` |

If the LEDs are inverted (on when they should be off), flip `leds_active_high` in `[pins]`.

## C. The IMU is the right way round

Still on USB, monitor running. The firmware assumes the chip's axes are the body's: x forward,
y left, z up (`[imu] mount_rotation`).

| # | Do | `rpy` must show | Result |
| --- | --- | --- | --- |
| C1 | Flat on the table | roll and pitch within a degree or two of zero | `[measure]` |
| C2 | Lift the **left** side (M3, M4) | roll positive | `[measure]` |
| C3 | Push the **nose** down | pitch positive | `[measure]` |
| C4 | Turn it counter-clockwise seen from above | yaw increasing | `[measure]` |
| C5 | Hold it upside down | roll or pitch near 180 | `[measure]` |

A wrong sign or swapped axes means the chip is turned on this board. Write the rotation into
`mount_rotation` (each row is a body axis written in chip axes), regenerate, reflash, repeat.
**Do not go on with a wrong sign**: a controller with the sign flipped is positive feedback.

## D. Battery in, propellers still off

Switch lead off, battery connected, then switch on.

| # | Check | Expected | Result |
| --- | --- | --- | --- |
| D1 | No motor moves at power-on, during boot, or during a reset (press RESET) | silent | `[measure]` |
| D2 | Telemetry battery voltage against the multimeter | within 0.1 V (divider ratio 2.0) | `[measure]` |
| D3 | `uv run drone gcs motor --motor 1 --permille 100 --ms 1000` | only the **front-right** motor spins, for one second | `[measure]` |
| D4 | Same for motors 2, 3, 4 | back right, back left, front left | `[measure]` |
| D5 | Direction of each (a strip of tape on the shaft) | M1, M3 counter-clockwise; M2, M4 clockwise | `[measure]` |
| D6 | During a motor test, `uv run drone gcs stop` | stops at once | `[measure]` |
| D7 | During a motor test, switch the lead off | stops, board goes dark | `[measure]` |
| D8 | Start a 3 s test and pull the laptop off the Wi-Fi | the test still ends by itself after 3 s | `[measure]` |

If the wrong motor spins, the gate pins are permuted: fix `[pins]`. If a direction is wrong,
swap that motor's two wires (do not fix it in software: the propeller types are fixed by
direction).

## E. Arming logic, propellers off

`uv run drone gcs rig --cap 100 --seconds 5` arms and commands the capped thrust.

| # | Check | Expected | Result |
| --- | --- | --- | --- |
| E1 | Drone tilted more than 10 degrees | `acks: ['ok', 'not_level']`, nothing spins | `[measure]` |
| E2 | Level and still | arms, red LED on, all four spin gently | `[measure]` |
| E3 | While armed, tilt it by hand | the low side speeds up, the high side slows | `[measure]` |
| E4 | While armed, tilt past about 65 degrees | all four stop; telemetry reason `tilt` | `[measure]` |
| E5 | While armed, kill the ground station (Ctrl-Z, not Ctrl-C) | within about 0.2 s the red LED blinks, the motors ramp down for 0.8 s and stop; reason `link_loss` | `[measure]` |

Only when every row above is filled in do the propellers go on, and then only on the thrust
stand ([06](06-tuning.md)) or the rig ([03](03-tether-rig.md)).
