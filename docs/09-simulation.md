# 09 Simulation

The controller was designed on a model before any hardware existed. This page says what the
model is, what was tested on it, and how far to trust it.

```sh
cd sim
uv sync
uv run drone design            # gains and stability margins
uv run drone report --plots    # every closed-loop scenario; pictures in sim/out/
uv run pytest                  # the same scenarios as assertions
```

## The pieces

| File | What |
| --- | --- |
| `params.py` | mass and inertia from the parts list in `params.toml` |
| `design.py` | loop shaping: gains from the model, margins checked ([derivation](derivations/04-pid-design.md)) |
| `codegen.py` | writes `firmware/drone-params/src/lib.rs` |
| `plant.py` | the physics: rigid body, motor lag, drag, floor, IMU with its filter and noise; and the rig as a one-axis body |
| `sitl.py` | runs `drone-sitl`, the firmware's own `drone-core`, and steps it with the physics |
| `scenarios.py` | the flights |
| `proto.py`, `fixtures.py` | the wire protocol and the golden files shared with Rust |
| `gcs.py` | the bench ground station for the real drone |

The simulated firmware is not a Python copy of the controller. `drone-sitl` is a small Rust
binary around the same `Core` the ESP32-S3 runs: it receives raw IMU counts and the same UDP
frames, and returns motor duties. A bug in the estimator or the state machine shows up here.

## What was tested

All numbers below are **simulation results on unmeasured parameters**. They show that the design
is consistent, not how the real drone flies.

| Scenario | Result |
| --- | --- |
| Hover for 6 s with sensor noise, gyro bias and motors 1 to 3 percent apart | tilt stays under 0.7 degrees, no saturation, mean duty 69 percent |
| 10 degree roll or pitch step | rise 0.13 s, overshoot 12 percent, settled in 0.2 s |
| The same with inertia plus or minus 30 percent, thrust plus 20 or minus 15 percent, motors 50 percent slower or faster, centre of mass 3 mm off | still stable, overshoot under 40 percent |
| Full throttle with a 20 degree roll and a yaw demand | mixer saturates; roll reaches 18 degrees; yaw is shed; no wind-up on the way back |
| Link lost in a 15 degree bank at 0.5 m | failsafe 0.18 s after the last setpoint, level, motors off at 0.94 s, touches down at 1.5 m/s |
| Flipped by an outside torque | motors off 6 ms after passing 65 degrees |
| Stop, IMU loss | motors off on the next tick |
| On the rig, throttle capped at 30 percent | step rise 0.14 s, a finger tap recovered in 0.43 s |

Stability margins of the design (`uv run drone design`): rate loop 69 degrees and 14.6 dB,
angle loop 55 degrees and 14.2 dB at the nominal model; never under 46 degrees and 9.8 dB across
the perturbed models. The requirement in `[control]` is 45 degrees and 6 dB.

## What the model leaves out

- Aerodynamics beyond a linear drag: no ground effect, no propeller wash on the cage, no
  blade flapping.
- Battery sag: thrust falls as the cell empties; the model's thrust is constant.
- Vibration. The IMU noise is white; real motor vibration has lines at the rotor frequencies.
- Timing jitter. The simulated loop is exactly 500 Hz with one tick of actuation delay.
- Frame flex. A PCB arm is not rigid.
- The link-loss touchdown speed depends on height: from 0.5 m the ramp ends before the ground.
  From higher it would fall the rest of the way. The drone is not meant to be higher.

## One thing the simulation taught

The first estimator gain (`mahony_kp = 1.0`) made a held 10 degree tilt creep to almost 19
degrees of true tilt in 1.5 s, because in flight the accelerometer pulls the estimate towards
the thrust axis. The gain is now 0.4, the value Bitcraze's Crazyflie firmware uses in its
`sensfusion6.c`, and the creep is about 4 degrees. The explanation is in
[`derivations/03`](derivations/03-attitude-estimator.md).
