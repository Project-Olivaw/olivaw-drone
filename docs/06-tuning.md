# 06 Tuning

The gains in the firmware are not typed in: they are computed from the model in
`hardware/params.toml` (see [`derivations/04-pid-design.md`](derivations/04-pid-design.md)).
Tuning this drone therefore means **measuring the model**, regenerating, and checking that the
rig agrees with the simulator. Turning a gain by hand is the last resort, and it is done by
changing a requirement in `[control]`.

After any change:

```sh
cd sim && uv run drone codegen && uv run drone fixtures && uv run drone design
./scripts/verify.sh && ./scripts/flash.sh
```

## 1. Weigh everything

Scale, 0.01 g. Board, one motor with its mount, one propeller, the battery, the cage, and the
whole drone ready to fly. Write them into `[mass]`, `[motors]`, `[props]`, `[battery]`.
`uv run drone design` prints the total mass and the hover fraction: it should match what you
weighed and, later, the stock firmware's hover setting.

## 2. Thrust stand

A drone sitting upright on a scale blows on the pan and the reading means nothing. So it goes
**upside down**: the propellers push the drone onto the scale and the air leaves upwards.

1. Strap the drone, inverted, to a block of at least 200 g (a wooden block with a strap). Cage
   on. Stand the block on the scale so the propellers are 10 cm or more above the pan.
2. Battery full, on the switch lead. Tare the scale. Glasses on.
3. One motor at a time, 2 s per point:
   `uv run drone gcs motor --motor 1 --permille 200 --ms 2000`, then 400, 600, 800, 1000.
   Read the scale during the second half of each burst. Thrust in newton is grams times 0.00981.
4. Let the motor cool between points. Note the battery voltage from the telemetry at each point:
   a brushed motor's thrust follows the voltage, so do the whole table on one fresh charge and
   repeat the 1000 point at the end to see the sag.
5. Repeat for the four motors.

Fit `thrust / max = a d + (1 - a) d^2` (d is the duty from 0 to 1): `max` is the mean of the
four readings at 1000, and `a` follows from the 500-ish point: `a = (u - d^2) / (d - d^2)` with
`u` the thrust fraction measured at duty `d`. Write `max_thrust_n` and
`thrust_linear_fraction`. If the four motors differ by more than 10 percent, find out why (a
bent shaft, a rubbing cage) before blaming the controller.

**Sanity check that needs no stand:** total mass times 9.81, divided by four times the maximum
thrust, is the hover fraction. Over about 0.65 there is too little thrust left to control with:
fly without the cage, or with the bigger propellers, or a lighter battery.

## 3. Motor time constant

`[motors] time_constant_s` (0.040 s assumed) sets the derivative gain and how fast the rate loop
may be. Record the sound of a motor stepping from 300 to 700 with a phone, look at the
spectrogram, and read how long the pitch takes to cover 63 percent of its change. Rough is fine:
the design keeps its margins with the constant 50 percent off either way (`uv run drone design`).

## 4. The rig tells you whether the model is right

Run the step from [03](03-tether-rig.md) and compare with `uv run drone report rig_step --plots`.

| On the rig | Likely cause | Change |
| --- | --- | --- |
| Slow, soft, large steady error | less thrust or more inertia than modelled | re-measure thrust; check the battery; then lower `angle_bandwidth_ratio` no further than 4 |
| Fast buzz, motors sound rough | derivative amplifying gyro noise | lower `derivative_filter_hz` (40) or choose a stronger IMU filter (`[imu] dlpf_hz = 42`, and update `dlpf_delay_ms`: more delay) |
| Slow oscillation, a few per second, growing | delay or motor lag larger than modelled | raise `time_constant_s` and `loop_delay_ms` to what you measure; or lower `rate_crossover_rad_s` |
| Overshoot on steps, fine on taps | angle loop too close to the rate loop | raise `angle_bandwidth_ratio` |
| Holds an angle off level | board not level in the cradle, or accelerometer offset | level the cradle; trim is not implemented yet |
| Creeps for a second after a big move | integrator | raise `integral_ratio` |

The rig has one known lie: with the throttle capped at 30 percent, each motor has less thrust
to give than in a hover, so torque authority is lower than in flight and large steps saturate
sooner. Use steps of 10 degrees or less there.

## 5. What cannot be tuned on the rig

Yaw (the rig holds it), height, and the estimator's behaviour while the drone accelerates:
in flight the accelerometer cannot tell a steady tilt from level, so the estimate creeps towards
the thrust axis ([`derivations/03`](derivations/03-attitude-estimator.md)). The simulator shows
about 4 degrees of creep after holding a 10 degree tilt for 1.5 s. That is a property of the
method, shared with other small drones that fly on an IMU alone, and it is one of the reasons
free flight is a separate gate.
