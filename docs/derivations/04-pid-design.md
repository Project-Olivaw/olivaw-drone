# 04 PID design

`firmware/drone-control/src/{pid,cascade}.rs` implement it; `sim/src/drone_sim/design.py`
computes the gains from the model, and `uv run drone design` prints them with their margins.

## Structure

```
angle setpoint --(-)--> k_a --> rate setpoint --(-)--> PID --> angular acceleration --> x I --> torque
        ^ estimated angle              ^ gyro
```

Two loops per axis for roll and pitch. The inner loop controls the body rate with the gyro,
which is fast and clean. The outer loop is a plain gain on the angle error and outputs a rate.
Yaw has only the rate loop: without a magnetometer there is no heading to hold.

The rate PID outputs an **angular acceleration**, and the cascade multiplies it by the inertia
to get a torque. So the gains do not change when the inertia is re-measured: only the constant
`INERTIA_KG_M2` does.

**Worked number** (test `cascade::worked_number_from_the_derivation`), with round values
k_a = 10, k_p = 40, I = 7e-5: level and still, roll setpoint 0.1 rad. Rate setpoint
10 x 0.1 = 1 rad/s; acceleration 40 x 1 = 40 rad/s^2; torque 40 x 7e-5 = **2.8 mN m**.

## The plant the rate loop sees

From commanded angular acceleration to measured rate there are three things in the way:

```
G(s) = exp(-s T_d) / (s (tau s + 1))
```

- 1/s: acceleration integrates to rate. The gain is 1 because the command is already an
  acceleration (if the inertia and thrust model are right; the margins below cover being wrong).
- 1/(tau s + 1): the motor's thrust lag, tau = 40 ms.
- exp(-s T_d): dead time, T_d = 5 ms: the IMU's filter (2.8 ms), one loop period (2 ms), rounding.

## The rate PID

```
C(s) = k_p + k_i / s + k_d s / (s / w_f + 1)
```

1. **Derivative cancels the motor.** k_p + k_d s = k_p (1 + (k_d/k_p) s). Choosing
   k_d = k_p tau puts that zero on the motor's pole. What is left is an integrator and a delay,
   and the crossover frequency w_c is then set by k_p alone: the loop gain k_p / w has
   magnitude 1 at w_c = k_p.
2. **Choose the crossover.** w_c = 40 rad/s (6.4 Hz). The delay costs phase w_c T_d: higher
   crossover means less margin. 40 keeps the margin large while the model is unmeasured.
3. **Integral well below the crossover.** k_i = k_p w_c / 8: the PI corner is at w_c / 8 and
   costs atan(1/8) = 7.1 degrees there. The integrator removes steady torque errors: a centre
   of mass off-centre, a weak motor.
4. **Filter the derivative** at 40 Hz (w_f = 251 rad/s), or gyro noise goes straight to the
   motors.

`design.py` solves k_p numerically so that the gain of the whole loop, filter and integral
included, is exactly 1 at w_c. The result:

| | k_p (1/s) | k_i (1/s^2) | k_d |
| --- | --- | --- | --- |
| roll, pitch rate | 39.67 | 198.4 | 1.587 |
| yaw rate (w_c = 10 rad/s, no derivative) | 10.69 | 13.36 | 0 |

**Phase margin by hand**, roll rate loop, at w_c = 40 rad/s with the motor pole cancelled:

```
-90 (integrator) - 40 x 0.005 rad = -11.5 (delay) - 7.1 (PI corner) = -108.6 degrees
phase margin = 180 - 108.6 = 71.4 degrees
```

The numerical value is 69.5 degrees: the derivative filter takes back about two degrees of the
cancellation (test `test_phase_margin_by_hand`). Gain margin 14.6 dB.

**Worked number for the PID itself** (test `pid::proportional_and_integral_on_a_constant_error`),
round values k_p = 40, k_i = 200: an error of 0.5 rad/s held for 0.1 s gives P = 20 and
I = 200 x 0.5 x 0.1 = 10, so the output is **30 rad/s^2**.

## The angle loop

Seen from outside, the closed rate loop is roughly a unit gain up to w_c. Around it, the angle
loop k_a / s crosses over at about k_a. It must be well below the rate loop or the two fight:
k_a = w_c / 5 = **8 1/s**. Numerically (`design.py: angle_loop`): crossover 9.8 rad/s,
phase margin 55 degrees, gain margin 14.2 dB.

The first choice was w_c / 4 with a faster integral (w_c / 5). Its angle loop had 42 degrees at
the nominal model and 30 in the worst case below, under the 45 degree requirement, so both
ratios were relaxed. The requirement, not taste, set the gains.

## Margins when the model is wrong

The parameters are guesses, so the design is checked at the corners (`uv run drone design`,
test `test_every_margin_meets_the_requirement`). Requirement: 45 degrees, 6 dB.

| Model | Rate loop | Angle loop |
| --- | --- | --- |
| nominal | 69.5 deg, 14.6 dB | 55.2 deg, 14.2 dB |
| motor 50 % slower | 62.2, 17.8 | 52.2, 10.2 |
| motor 50 % faster | 70.8, 9.8 | 57.2, 20.8 |
| thrust (or 1/inertia) 30 % high | 63.7, 12.4 | 59.6, 16.4 |
| thrust 30 % low | 73.5, 17.7 | 46.8, 11.3 |
| slower and 30 % high | 60.7, 15.5 | 57.8, 12.4 |

## Details that matter in the code

- **Derivative on the measurement.** The D term differentiates the gyro, not the error, so a
  step in the setpoint does not kick the motors (test `a_setpoint_step_does_not_kick_the_derivative`).
- **Anti-windup.** The integrator is frozen while the output is at its limit, or the mixer
  reports saturation, **and** the error would push further in. An error that pulls back out
  still integrates (tests `the_integrator_stops_at_the_output_limit`,
  `the_integrator_stops_when_the_mixer_is_saturated`).
- **Reset.** Disarmed, or armed with the throttle under 3 percent, the motors are off and the
  loops are reset, so nothing winds up on the ground.
- **Limits.** Rate setpoint 400 degrees/s; acceleration 250 rad/s^2 (roll, pitch) and 15 (yaw),
  just under what the motors can give at hover ([01](01-quadrotor-dynamics.md)).
