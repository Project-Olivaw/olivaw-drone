# 01 Parts

The full list with counts is [`hardware/bom.md`](../hardware/bom.md). This page is the reasoning.

## The kit

A clone of Espressif's [ESP-Drone](https://github.com/espressif/esp-drone) with an ESP32-S3
module. In that design:

- the circuit board is the airframe: a centre plate with four arms, about 100 x 100 mm, and feet
  that snap off the same panel;
- four brushed coreless motors (7 mm cans) are soldered to pads at the arm tips, each switched by
  a low-side MOSFET with a pull-down on its gate and a flyback diode;
- the IMU is an MPU-6050 on I2C;
- there is **no power switch**: plugging the battery in powers the board and puts the battery
  voltage on the motors' positive side.

When the kit arrives, before anything else: photograph both sides of the board, weigh every part
on a 0.01 g scale, and write the numbers into `hardware/params.toml` where it says `[measure]`.

## The battery (to buy)

One LiPo cell with a 2-pin JST PH 2.0 plug, 300 to 380 mAh. What is established and what is not:

- **Connector and cell count: established.** Espressif's bill of materials lists the battery
  header as a 2-pin PH 2.0 and the cell as "300 mAh, PH2.0, forward polarity".
- **Polarity: check it.** PH 2.0 packs are sold in both polarities. Find the + mark next to the
  header on the board, and check the pack with a multimeter before the first connection.
- **Size: not established.** About 25 x 20 x 8 mm is assumed in the CAD. Measure the space
  under or over the board of the clone.
- **Discharge rate: choose high.** Four motors can draw several amperes together `[measure]`.

The owned **2S 1200 mAh packs must never be connected**: 7.4 V on 3.7 V motors and a one-cell
board.

## Printed parts

| Part | What it does |
| --- | --- |
| `guard` | A cage around each of the four propellers, joined into one piece. It clips onto the motor cans from below. About 8 g: it costs flight time and is worth it indoors |
| `rig_base`, `rig_upright` x2, `rig_cradle`, `rig_pad` | The one-axis tether rig ([03](03-tether-rig.md)) |
| `fit_test` | A small piece with the bearing seat, the insert hole and the motor clip. Print it first and adjust `params.toml` if a fit is wrong |

The cage is drawn for Espressif's geometry (84.5 mm between motor centres, estimated from their
board drawing, and 55 mm propellers). **Measure the clone before printing it**: motor spacing,
can diameter, propeller diameter, how far the can sticks out under the board. Change
`[frame]`, `[motors]`, `[props]` in `params.toml` and run `hardware/cad/cad.sh`.

## The switch lead (to make)

A short extension between battery and board with a switch in the positive wire, made from two
of the owned PH 2.0 connector sets. It is the disarm path that does not depend on the firmware.
The manual shows it; [07](07-safety.md) says why it exists and what its limits are.
