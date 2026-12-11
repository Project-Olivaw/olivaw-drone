# Bill of materials

Quantities for one drone and one tether rig. Numbers come from [`params.toml`](params.toml) and
[`cad/CAD_REPORT.md`](cad/CAD_REPORT.md). Nothing here has been weighed or measured yet.

## In transit

| Part | Qty | Notes |
| --- | --- | --- |
| "ESP32-S3 open-source flight control quadcopter, ESP-Drone model with Wi-Fi remote control", DIY kit | 1 | AliExpress, ordered 7 December 2026. Sold **without a battery**. A clone of Espressif's ESP-Drone: the PCB is the frame |

What the kit should contain, going by Espressif's own bill of materials for the ESP-Drone (the
clone may differ: check on arrival, `[measure]`):

| In the kit (expected) | Qty | Espressif's part |
| --- | --- | --- |
| Main board with ESP32-S3 module, IMU, four MOSFETs | 1 | MPU-6050 at I2C address 0x68 |
| Brushed coreless motors | 4 | 716 (7 x 16 mm) or 720 (7 x 20 mm); two turn each way |
| Propellers | 4 or more | 46 mm (55 mm optional), two A (clockwise) and two B (counter-clockwise) |
| Motor mounts or rubber rings, feet (snapped off the PCB panel) | 4 | 7 mm bore |

## Owned

| Part | Qty | Used for | Notes |
| --- | --- | --- | --- |
| JST PH 2.0 two-pin connector sets (plug with leads, socket) | 2 of 20 | the switch lead | check which wire is positive against the board before use |
| 623ZZ bearing (3 x 10 x 4 mm) | 2 | rig pivots | from the 68-piece kit |
| M3 heat-set inserts | 7 | 2 axle, 4 base, 1 ballast | from the 600-piece kit |
| M3 x 12 screws | 2 | pivot axles, through the bearings into the cradle | from the 2640-piece kit |
| M3 x 8 screws | 4 | uprights to base | |
| M3 x 16 screw | 1 | ballast under the cradle; add M3 nuts or washers to trim | |
| Filament: PETG, TPU 95A | | printed parts | about 185 g of PETG and 3 g of TPU as solid volume; less with infill |
| ESP32-S2 Mini, MPU-6500 / MPU-9250 breakout | 1 each | optional: a desk copy of the IMU for reading the driver | the S2 has no FPU and is not a build target here |
| 2S 1200 mAh LiPo packs | | **not for this drone** | 7.4 V would destroy the 3.7 V motors and the board |

## To print

| Part | Qty | Material | Mass, solid (g) | Notes |
| --- | --- | --- | --- | --- |
| `fit_test` | 1 | PETG | 5.0 | print first: bearing seat, insert hole, motor clip |
| `guard` | 1 | PETG | 8.2 | the propeller cage; two perimeters, no supports |
| `rig_base` | 1 | PETG | 66.8 | |
| `rig_upright` | 2 | PETG | 35.0 each | outer face down |
| `rig_cradle` | 1 | PETG | 32.9 | |
| `rig_pad` | 1 | TPU 95A | 2.6 | between cradle and board |

## To buy

| Part | Qty | Why | What to look for |
| --- | --- | --- | --- |
| 1S LiPo, 3.7 V | 2 or 3 | the kit has none | **Connector: 2-pin JST PH 2.0.** Espressif's bill of materials names a "300 mAh, PH2.0, forward polarity" cell (350 mAh as an option), and their board header is a 2-pin 2.0 mm PH. Capacity 300 to 380 mAh, a high-discharge cell of the kind sold for micro quadcopters. Size about 25 x 20 x 8 mm `[measure]`: the space on the clone is not known until it arrives, so measure the board before ordering if you can wait. **Polarity is not standardised on PH 2.0 packs**: check it with a multimeter against the + mark on the board before the first connection; a reversed pack destroys the board |
| 1S LiPo charger with PH 2.0 ports | 1 | charging | charges at 1C or less (0.3 A for a 300 mAh cell), stops at 4.20 V. Never charge unattended |
| Switch, rated 5 A DC or more (rocker or toggle) | 1 | the switch lead: the disarm path that does not depend on the firmware | the full-throttle current is `[measure]`; the small slide switches on breakout boards are rated well under 1 A and are not suitable |
| Hook-and-loop strap, 10 mm wide, 20 cm | 1 | holds the drone on the rig cradle | |
| Scale, 0.01 g resolution, 200 g or more | 1 | thrust stand ([`docs/06-tuning.md`](../docs/06-tuning.md)) and weighing every part | skip if one is owned |
| LiPo-safe bag or a metal box | 1 | charging and storage | |

Also needed, probably owned: a multimeter, a soldering iron (the motors are soldered to the
board), a USB-C or micro-USB data cable `[measure: which one the clone has]`, safety glasses.

## Why not the 2S packs

The motors are 3.7 V coreless types wired straight to the battery through a MOSFET, and the
board's regulator and battery sensing are designed for one cell. Two cells in series double the
voltage. Keep the 2S packs for another robot.
