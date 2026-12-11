# 01 Quadrotor dynamics

What the simulator integrates (`sim/src/drone_sim/plant.py`) and what the controller is designed
on. Every parameter value is from `hardware/params.toml` and is a guess until measured.

## Frames and signs

Body frame, fixed to the drone: **x forward, y left, z up**, origin at the centre of the board.
World frame: z up. A right-handed rotation about each body axis defines the angles:

| Angle | About | Positive when |
| --- | --- | --- |
| roll | +x | the left side goes up |
| pitch | +y | the nose goes down |
| yaw | +z | it turns counter-clockwise seen from above |

The attitude is a unit quaternion q that turns body vectors into world vectors.

## Forces and torques from the motors

Motor i sits at (x_i, y_i, 0) and pushes with thrust f_i along body +z. With the motors on a
square of side 2h (h = 42.25 mm):

| Motor | Position | x | y | Spin s_i (+1 = counter-clockwise) |
| --- | --- | --- | --- | --- |
| M1 | front right | +h | -h | +1 |
| M2 | back right | -h | -h | -1 |
| M3 | back left | -h | +h | +1 |
| M4 | front left | +h | +h | -1 |

Total thrust: T = f1 + f2 + f3 + f4.

Torque is r x F with F = (0, 0, f_i):

- about x (roll): tau_x = sum of y_i f_i = h (-f1 - f2 + f3 + f4). More thrust on the left
  lifts the left side. Positive roll, as defined.
- about y (pitch): tau_y = sum of -x_i f_i = h (-f1 + f2 + f3 - f4). More thrust at the back
  lifts the tail, so the nose goes down. Positive pitch.
- about z (yaw): a propeller turning counter-clockwise is pushed by the air with a clockwise
  drag torque, which passes to the body. With c the ratio of drag torque to thrust (6 mm,
  guessed): tau_z = sum of -s_i c f_i = c (-f1 + f2 - f3 + f4). Speeding up the clockwise
  propellers turns the body counter-clockwise.

## Equations of motion

With m the mass, I the diagonal inertia, omega the body rates, v the world velocity:

```
m dv/dt     = R(q) (0, 0, T) - m g (0, 0, 1) - k_d v
I domega/dt = tau - omega x (I omega) - k_w omega
dq/dt       = 1/2 q (0, omega)
```

k_d and k_w are small linear drags (guessed). Each motor's thrust follows its command with a
first-order lag: tau_m df/dt = f_cmd - f, tau_m = 40 ms (guessed; coreless motors with a
plastic propeller are in the tens of milliseconds).

## Motor: thrust from duty

A brushed motor on a MOSFET sees an average voltage proportional to the PWM duty d. Thrust goes
with the square of the propeller speed, and the speed is roughly linear in voltage above a
threshold. A second-order polynomial through zero is the usual fit (Bitcraze publish one for
the Crazyflie's motors, see [`papers/README.md`](../papers/README.md)):

```
f / f_max = a d + (1 - a) d^2
```

with a between 0 (pure square law) and 1. Here a = 0.4 and f_max = 0.25 N, both to be measured
on the thrust stand. The firmware needs the inverse, duty for a wanted thrust fraction u:

```
d = (-a + sqrt(a^2 + 4 (1 - a) u)) / (2 (1 - a))
```

**Worked number** (test `thrust::worked_number_from_the_derivation`): a = 0.4, u = 0.5:
d = (-0.4 + sqrt(0.16 + 1.2)) / 1.2 = (-0.4 + 1.1662) / 1.2 = **0.6385**.

## Mass and hover

| Part | g |
| --- | --- |
| Board with module | 14 |
| Battery | 9.5 |
| Cage | 8 |
| 4 x (motor 5 + mount 1 + propeller 0.5) | 26 |
| **Total** | **57.5** |

Weight: 0.0575 x 9.80665 = 0.564 N. The four motors give at most 1.0 N, so hover needs
**0.564 of full thrust**: 0.141 N per motor. The duty for that, from the inverse above with
u = 0.564: d = (-0.4 + sqrt(0.16 + 1.3536)) / 1.2 = **0.692** (test
`test_hover_duty_holds_height`). That is a small margin. A drone that hovers at 69 percent duty
has only 0.109 N per motor left for control, and this number is the first thing to check against
the real kit.

## Inertia

Point masses at the arm tips dominate. Each corner (6.5 g) is h from both the x and the y axis:

```
I_xx (corners) = 4 x 0.0065 x 0.04225^2 = 4.64e-5 kg m^2
```

Adding the board (a plate for the core, rods for the arms), the battery and the cage hoops as
thin rings (`sim/src/drone_sim/params.py`) gives I_xx = 6.92e-5, I_yy = 6.94e-5,
I_zz = 1.37e-4 kg m^2. About z each corner is h sqrt(2) away, so I_zz is close to twice I_xx.

**Worked number** (test `test_roll_acceleration_by_hand`): 0.01 N more on each left motor and
0.01 N less on each right one is tau_x = 4 x 0.01 x 0.04225 = 1.69 mN m, an angular acceleration
of 1.69e-3 / 6.92e-5 = **24.4 rad/s^2**.

## Authority at hover

From hover each motor can add 0.109 N. With all four pushing one way about an axis:

- roll or pitch: 4 h x 0.109 = 18.4 mN m, which is 266 rad/s^2. The rate loop's output limit
  is set just under it, at 250.
- yaw: 4 c x 0.109 = 2.6 mN m, which is 19 rad/s^2. Yaw is fourteen times weaker. Its limit is 15.

## What the accelerometer measures

An accelerometer measures specific force: (total force minus gravity) / m, in the body frame.
In flight that is thrust plus drag: (0, 0, T/m) - (k_d/m) R^T v. Gravity itself is invisible.
At rest on the table it reads the floor's push, (0, 0, +1 g) turned into the body frame, which
is why the estimator can find "up" before take-off. The consequences are in
[03](03-attitude-estimator.md).
