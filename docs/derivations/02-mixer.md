# 02 The mixer

The controller asks for a total thrust T and three torques. The mixer turns that into four motor
thrusts (`firmware/drone-control/src/mixer.rs`; the Python reference is
`sim/src/drone_sim/mixer.py`).

## Allocation

From [01](01-quadrotor-dynamics.md), as a matrix:

```
| T     |   |  1   1   1   1 | | f1 |
| tau_x | = | -h  -h   h   h | | f2 |
| tau_y |   | -h   h   h  -h | | f3 |
| tau_z |   | -c   c  -c   c | | f4 |
```

The four rows are orthogonal to each other, so the inverse is each row divided by its squared
length (4, 4h^2, 4h^2, 4c^2), transposed:

```
f1 = T/4 - tau_x/(4h) - tau_y/(4h) - tau_z/(4c)
f2 = T/4 - tau_x/(4h) + tau_y/(4h) + tau_z/(4c)
f3 = T/4 + tau_x/(4h) + tau_y/(4h) - tau_z/(4c)
f4 = T/4 + tau_x/(4h) - tau_y/(4h) + tau_z/(4c)
```

With h = 42.25 mm and c = 6 mm: 1/(4h) = **5.917 N per N m** for roll and pitch,
1/(4c) = **41.67 N per N m** for yaw. These are the generated constants
`MIX_ROLL_N_PER_NM`, `MIX_PITCH_N_PER_NM`, `MIX_YAW_N_PER_NM`.

**Worked numbers** (test `mixer::worked_numbers_from_the_derivation`), hovering at T = 0.56 N,
so 0.14 N each:

- tau_x = +2 mN m: the left motors M3, M4 gain 5.917 x 0.002 = 0.0118 N, the right ones lose it:
  (0.1282, 0.1282, 0.1518, 0.1518).
- tau_y = +2 mN m: the back motors M2, M3 gain: (0.1282, 0.1518, 0.1518, 0.1282).
- tau_z = +0.5 mN m: the clockwise propellers M2, M4 gain 41.67 x 0.0005 = 0.0208 N:
  (0.1192, 0.1608, 0.1192, 0.1608).

Compare with the stock firmware's mixer, which works in PWM counts, not newtons:
m1 = t - r/2 + p/2 + y. Its pitch sign is opposite because its pitch is positive nose-up.

## Saturation

Each motor gives between 0 and f_max. Near hover at 69 percent duty there is little room, so
what happens at the limits matters. The order of priority:

1. **Roll and pitch torque.** They keep the drone upright.
2. **Total thrust.** Losing some height is better than losing attitude.
3. **Yaw torque.** A drone that turns slowly is still flying.

The algorithm:

1. Compute the roll and pitch part of each motor, d_i. If the largest minus the smallest exceeds
   f_max, no thrust level can fit them: scale both torques by the same factor so it just fits
   (the direction of the torque is kept).
2. Compute the yaw part. It may use only the range roll and pitch left:
   f_max - (max d_i - min d_i). Scale yaw down to that, to zero if nothing is left.
3. Add them. Choose the base thrust T/4, then slide it up or down so the lowest motor is not
   below 0 and the highest not above f_max. Step 1 and 2 guarantee one such position exists.

Whenever anything was scaled or slid, the mixer reports `saturated`. The rate loops then stop
integrating in the direction that pushes further into the limit ([04](04-pid-design.md)).

**Worked case** (in `fixtures/mixer.json`, "yaw saturates"): T = 0.56 N, tau_x = 2 mN m,
tau_z = 5 mN m. Roll needs plus and minus 0.0118 N: a spread of 0.0237 N. Yaw asks for plus and
minus 0.2083 N: a spread of 0.4167 N, but only 0.25 - 0.0237 = 0.2263 N is left, so yaw is
scaled by 0.543 to plus and minus 0.1132 N. The sum per motor is (-0.1250, +0.1013, -0.1013,
+0.1250) around a base of 0.14: the lowest would be 0.015 and the highest 0.265, over the
limit, so the base slides down to 0.125. Result: **(0, 0.2263, 0.0237, 0.25) N**. Roll torque
is exactly the 2 mN m asked; yaw is 2.7 of the 5 mN m; total thrust is 0.50 instead of 0.56 N.
