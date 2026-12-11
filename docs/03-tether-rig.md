# 03 The tether rig

A flight controller under development will, at some point, command full throttle while upside
down. The rig is where that happens harmlessly.

![The rig](manual/img/hero.png)

## What it is

A cradle that holds the drone by its centre and turns on two 623ZZ bearings, so the drone can
roll (or, turned 90 degrees in the cradle, pitch) and do nothing else.

| | |
| --- | --- |
| Axis | the drone's x axis, through the top face of the board, 85 mm above the table |
| Bearings | 2 x 623ZZ pressed into the uprights; M3 x 12 screws are the axles, threaded into inserts in the cradle |
| Travel | plus and minus 35 degrees, then a peg on each upright meets the end of a slot in the cradle |
| Holding | a TPU pad under the board and a 10 mm hook-and-loop strap over it, through slots in the cradle wings, clear of the propellers |
| Balance | the moving part hangs with its centre of mass 1.5 mm under the axis (CAD estimate), so it settles level; an M3 screw under the cradle takes nuts as trim weight |

Why the balance matters: a drone in the air has no restoring torque. A rig with a low centre of
mass is a pendulum, and a pendulum hides a bad controller by levelling itself. The cradle is
shaped so the centre of mass sits almost on the axis; the simulator's rig model includes the
small pendulum term that is left (`[rig] pendulum_nm_per_rad`, `[measure]`).

## What it tests, and what it cannot

It tests one attitude loop at a time with real motors, real propellers, real sensor noise and
real delay: the things the simulator guesses. It cannot test yaw, height, the coupling between
axes, or anything about flying in moving air. Passing the rig is necessary, not sufficient.

## Using it

Build it from the [manual](manual/README.md). Then, every session:

1. Rig on a table, base held with a clamp or a weight. Nothing loose within reach of the air.
2. Drone strapped in, propellers and cage on, switch lead **off** and its switch at arm's length
   from the propellers.
3. Laptop on the drone's Wi-Fi. Glasses on.
4. Switch on, hold the cradle level and still for two seconds (gyro calibration), let go.
5. Run:

```sh
cd sim
uv run drone gcs monitor --seconds 5            # telemetry only: check roll reads about zero
uv run drone gcs rig --cap 300 --seconds 10     # arm, hold level at 30 % thrust, stop
uv run drone gcs rig --cap 300 --seconds 10 --step 10   # a 10 degree step halfway through
```

`--cap` is the throttle cap in thousandths of full thrust. 300 is below the hover value (about
560 in the model): the drone cannot lift itself or the rig. Ctrl-C sends stop. The switch is the
back-up.

Tilt the cradle by hand before arming and watch `rpy`: left side up must read positive roll.
If the sign is wrong the loop will drive into the stop at full authority: fix
`[imu] mount_rotation` first ([05](05-bring-up-props-off.md)).

## What the simulator expects here

From `uv run drone report rig_step`, with guessed parameters, so only as an order of magnitude:
a 10 degree step rises in about 0.14 s with about 5 percent overshoot, and a finger tap of
2 mN m for 0.1 s moves it about 3 degrees and is gone in under half a second. A real rig that
oscillates, or takes seconds, means the model is wrong somewhere: go to [06](06-tuning.md).

## Pitch

Unstrap, turn the drone 90 degrees in the cradle so its y axis lies along the pivots, strap it
again, and tell the ground station nothing: the firmware controls both axes all the time; the
rig just frees a different one. Use `--roll` only for the roll set-up. A `--pitch` option is
not written yet; add it to `sim/src/drone_sim/gcs.py` when the roll axis has passed.
