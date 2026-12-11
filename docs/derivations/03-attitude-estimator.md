# 03 The attitude estimator

`firmware/drone-control/src/mahony.rs`. The filter is the explicit complementary filter of
Mahony, Hamel and Pflimlin (2008), in its quaternion form with the accelerometer as the only
reference direction.

## The two sensors

- The **gyro** measures the body rates. Integrating them gives the attitude, exactly, for a
  while: any constant bias b makes the estimate drift by b radians per second.
- The **accelerometer**, at rest, measures the direction of "up" in the body frame. It knows
  roll and pitch without drift, but it is noisy, and it is wrong whenever the drone accelerates.

A complementary filter trusts the gyro at high frequency and the accelerometer at low frequency.

## The filter

Let q be the estimate, and u_est = R(q)^T (0, 0, 1) the direction the estimate says "up" has in
the body frame. Let u_meas be the accelerometer reading scaled to length 1. The error

```
e = u_meas x u_est
```

is a small rotation vector: its direction is the axis about which the estimate must turn, and
its length is the sine of the angle between the two. Feed it back into the rate that is
integrated:

```
b      <- b + k_i e dt                    (integral: learns the gyro bias)
omega' = omega_gyro + k_p e + b
q      <- q + 1/2 q (0, omega') dt, then renormalise
```

**Why the sign is right.** Suppose the truth is level, so u_meas = (0, 0, 1), and the estimate
has a roll error of +theta, so u_est = (0, sin theta, cos theta). Then
e = (0,0,1) x (0, sin theta, cos theta) = (-sin theta, 0, 0): a negative roll rate, proportional
to the error. The estimate turns back.

## How fast: the time constant

For a small error theta and a still drone, d theta/dt = -k_p theta, so the error decays as
exp(-k_p t). The time constant is 1/k_p.

**Worked number** (test `mahony::tilt_error_decays_with_time_constant_one_over_kp`): k_p = 1,
k_i = 0, an initial error of 10 degrees. After 1 s: 10 x exp(-1) = **3.68 degrees**.

Seen as two filters, the gyro path is high-passed and the accelerometer path low-passed, both
with corner k_p rad/s. The firmware uses k_p = 0.4 (corner at 0.064 Hz, time constant 2.5 s)
and k_i = 0.05.

## Boot

At power-on the first accelerometer reading inside the trust band sets q directly (roll and
pitch from the gravity direction, yaw zero), so the filter does not have to converge from
level. Separately, the gyro bias is measured as the mean of a 1.5 s window in which no axis
moved by more than 10 degrees/s, and subtracted. The drone will not arm before both are done.
The integral term only has to track the slow drift of the bias after that.

## When the accelerometer is not trusted

If the length of the reading differs from 1 g by more than 0.25 g, the correction is skipped
for that step and the gyro alone is integrated. That covers a punch of thrust, a free fall, a
bump (test `gyro_alone_is_followed_when_the_accelerometer_is_not_trusted`).

## The limit of the method: flight

In flight the accelerometer does not measure gravity at all ([01](01-quadrotor-dynamics.md)).
It measures thrust, which points along the body z axis whatever the attitude is, plus drag.
A drone held at a steady 10 degree tilt in still air reads (almost) "z up, 1.015 g", exactly
what it reads when level. Inside the trust band, the filter believes it and turns the estimate
towards level at k_p x 10 degrees = 4 degrees per second with k_p = 0.4.

The controller then sees an attitude smaller than the truth and tilts further to hold its
setpoint. What saves it is drag: as the drone picks up sideways speed, drag adds a sideways
component to the reading that does show the tilt. In the simulator, holding 10 degrees for
1.5 s ends with the truth about 4.4 degrees beyond the estimate (`estimate_drift_after_1s5_deg`
in `uv run drone report roll_step`); with k_p = 1 the same test crept to almost 19 degrees.

This is why k_p is small, why it cannot be zero (the bias would win), and why a drone that
flies on an IMU alone always needs a pilot or another sensor to hold position. Bitcraze's
Crazyflie firmware uses the same k_p = 0.4 in its `sensfusion6.c`. Faessler, Franchi and
Scaramuzza (2018) show how rotor drag enters the model. Both are in
[`papers/README.md`](../papers/README.md).

On the tether rig none of this applies: the drone does not accelerate, the accelerometer sees
gravity through the cradle, and the estimate is as good as on the table.
