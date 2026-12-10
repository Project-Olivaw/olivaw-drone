//! The X-quad mixer: collective thrust and three torques in, four motor thrusts out.
//! When the motors cannot deliver everything, roll and pitch torque are kept first, then the
//! collective thrust, then yaw. `docs/derivations/02-mixer.md`.

/// Number of motors.
pub const MOTORS: usize = 4;

/// The allocation: how much each motor's thrust changes per unit of torque.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mixer {
    /// Newton of thrust on each motor per newton metre of roll torque.
    pub roll_n_per_nm: [f32; MOTORS],
    /// The same for pitch torque.
    pub pitch_n_per_nm: [f32; MOTORS],
    /// The same for yaw torque.
    pub yaw_n_per_nm: [f32; MOTORS],
    /// Largest thrust of one motor, newton.
    pub max_thrust_n: f32,
}

/// What the mixer decided.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mixed {
    /// Thrust per motor, newton, each between 0 and the maximum.
    pub thrust_n: [f32; MOTORS],
    /// True if any demand was scaled or the collective thrust was shifted.
    pub saturated: bool,
}

fn spread(v: [f32; MOTORS]) -> (f32, f32) {
    let mut lo = v[0];
    let mut hi = v[0];
    for x in v {
        lo = lo.min(x);
        hi = hi.max(x);
    }
    (lo, hi)
}

impl Mixer {
    /// Mix `thrust_n` (sum of the four motors) with roll, pitch and yaw torque in newton metre.
    pub fn mix(&self, thrust_n: f32, torque_nm: [f32; 3]) -> Mixed {
        let f_max = self.max_thrust_n;
        let mut saturated = false;
        // 1. roll and pitch: scaled together only if their spread alone exceeds a motor's whole range
        let mut rp = [0.0; MOTORS];
        for i in 0..MOTORS {
            rp[i] = self.roll_n_per_nm[i] * torque_nm[0] + self.pitch_n_per_nm[i] * torque_nm[1];
        }
        let (lo, hi) = spread(rp);
        if hi - lo > f_max {
            let k = f_max / (hi - lo);
            rp = rp.map(|x| x * k);
            saturated = true;
        }
        let (lo, hi) = spread(rp);
        // 2. yaw takes what range is left
        let mut yaw = self.yaw_n_per_nm.map(|g| g * torque_nm[2]);
        let (ylo, yhi) = spread(yaw);
        let room = f_max - (hi - lo);
        if yhi - ylo > room {
            let k = if yhi - ylo > 0.0 {
                (room / (yhi - ylo)).max(0.0)
            } else {
                0.0
            };
            yaw = yaw.map(|x| x * k);
            saturated = true;
        }
        let mut delta = [0.0; MOTORS];
        for i in 0..MOTORS {
            delta[i] = rp[i] + yaw[i];
        }
        // 3. slide the collective thrust so that every motor fits between 0 and its maximum
        let (lo, hi) = spread(delta);
        let mut base = thrust_n.clamp(0.0, MOTORS as f32 * f_max) / MOTORS as f32;
        if base + hi > f_max {
            base = f_max - hi;
            saturated = true;
        } else if base + lo < 0.0 {
            base = -lo;
            saturated = true;
        }
        Mixed {
            thrust_n: delta.map(|d| (base + d).clamp(0.0, f_max)),
            saturated,
        }
    }

    /// The thrust sum and torques a set of motor thrusts produces (the inverse of the allocation,
    /// used by tests: mixing then un-mixing must return the demand).
    pub fn wrench(&self, thrust_n: [f32; MOTORS]) -> (f32, [f32; 3]) {
        let mut total = 0.0;
        let mut torque = [0.0; 3];
        for i in 0..MOTORS {
            total += thrust_n[i];
            // the allocation columns are orthogonal with equal magnitudes, so the pseudo-inverse is the transpose scaled
            torque[0] += thrust_n[i] / (self.roll_n_per_nm[i] * MOTORS as f32);
            torque[1] += thrust_n[i] / (self.pitch_n_per_nm[i] * MOTORS as f32);
            torque[2] += thrust_n[i] / (self.yaw_n_per_nm[i] * MOTORS as f32);
        }
        (total, torque)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// derivations/02: half motor spacing h = 42.25 mm gives 1 / (4 h) = 5.917 N per N m for roll and
    /// pitch; c = 6 mm gives 1 / (4 c) = 41.67 N per N m for yaw. M1 FR ccw, M2 BR cw, M3 BL ccw, M4 FL cw.
    const M: Mixer = Mixer {
        roll_n_per_nm: [-5.917, -5.917, 5.917, 5.917],
        pitch_n_per_nm: [-5.917, 5.917, 5.917, -5.917],
        yaw_n_per_nm: [-41.67, 41.67, -41.67, 41.67],
        max_thrust_n: 0.25,
    };

    fn close(a: [f32; 4], b: [f32; 4]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 2e-4)
    }

    #[test]
    fn worked_numbers_from_the_derivation() {
        // hover at 0.56 N total: 0.14 N each
        assert!(close(M.mix(0.56, [0.0; 3]).thrust_n, [0.14; 4]));
        // +2 mN m of roll (left side up): the left motors M3, M4 gain 0.0118 N, the right ones lose it
        let m = M.mix(0.56, [2.0e-3, 0.0, 0.0]);
        assert!(close(m.thrust_n, [0.1282, 0.1282, 0.1518, 0.1518]) && !m.saturated);
        // +2 mN m of pitch (nose down): the back motors M2, M3 gain
        assert!(close(
            M.mix(0.56, [0.0, 2.0e-3, 0.0]).thrust_n,
            [0.1282, 0.1518, 0.1518, 0.1282]
        ));
        // +0.5 mN m of yaw (counter-clockwise): the clockwise propellers M2, M4 gain 0.0208 N
        assert!(close(
            M.mix(0.56, [0.0, 0.0, 5.0e-4]).thrust_n,
            [0.1192, 0.1608, 0.1192, 0.1608]
        ));
    }

    #[test]
    fn unsaturated_mixing_delivers_the_demand() {
        let demand = [1.5e-3, -1.0e-3, 3.0e-4];
        let m = M.mix(0.5, demand);
        let (thrust, torque) = M.wrench(m.thrust_n);
        assert!(!m.saturated && (thrust - 0.5).abs() < 1e-5);
        for i in 0..3 {
            assert!((torque[i] - demand[i]).abs() < 1e-6, "axis {i}: {}", torque[i]);
        }
    }

    #[test]
    fn yaw_is_given_up_before_roll() {
        let m = M.mix(0.56, [2.0e-3, 0.0, 5.0e-3]);
        let (_, torque) = M.wrench(m.thrust_n);
        assert!(m.saturated);
        assert!((torque[0] - 2.0e-3).abs() < 1e-6, "roll kept: {}", torque[0]);
        assert!(torque[2] > 0.0 && torque[2] < 5.0e-3, "yaw cut: {}", torque[2]);
    }

    #[test]
    fn the_collective_gives_way_to_roll_at_both_ends() {
        let top = M.mix(1.0, [4.0e-3, 0.0, 0.0]);
        let (thrust, torque) = M.wrench(top.thrust_n);
        assert!(top.saturated && thrust < 1.0 && (torque[0] - 4.0e-3).abs() < 1e-6);
        let bottom = M.mix(0.0, [4.0e-3, 0.0, 0.0]);
        let (thrust, torque) = M.wrench(bottom.thrust_n);
        assert!(bottom.saturated && thrust > 0.0 && (torque[0] - 4.0e-3).abs() < 1e-6);
    }

    #[test]
    fn a_demand_beyond_the_motors_keeps_its_direction_and_stays_in_range() {
        let m = M.mix(0.5, [4.0e-2, 1.0e-2, 0.0]);
        let (_, torque) = M.wrench(m.thrust_n);
        assert!(m.saturated && m.thrust_n.iter().all(|f| (0.0..=0.25).contains(f)));
        assert!(
            (torque[0] / torque[1] - 4.0).abs() < 1e-3,
            "roll to pitch ratio kept: {torque:?}"
        );
    }
}
