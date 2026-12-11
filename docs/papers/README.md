# Related papers and projects

A reading list for taking this drone further. Every link was opened when the entry was added
(December 2026). **Read first** marks the four to start with.

## How does a quadrotor move, and how is it controlled?

| | Paper | What to take from it for this drone |
| --- | --- | --- |
| **Read first** | R. Mahony, V. Kumar, P. Corke. *Multirotor Aerial Vehicles: Modeling, Estimation, and Control of Quadrotor.* IEEE Robotics and Automation Magazine, 2012. [doi:10.1109/MRA.2012.2206474](https://doi.org/10.1109/MRA.2012.2206474) | The tutorial: the same rigid-body model, mixer and cascaded attitude control as `docs/derivations/`, with the aerodynamics this repository leaves out. |
| | D. Brescianini, M. Hehn, R. D'Andrea. *Nonlinear Quadrocopter Attitude Control: Technical Report.* ETH Zurich, 2013. [doi:10.3929/ethz-a-009970340](https://doi.org/10.3929/ethz-a-009970340) | An attitude controller on quaternions that gives up yaw before tilt: the next step after the Euler-angle P loop in `cascade.rs`. |
| | T. Lee, M. Leok, N. H. McClamroch. *Control of Complex Maneuvers for a Quadrotor UAV using Geometric Methods on SE(3).* 2010. [arXiv:1003.2005](https://arxiv.org/abs/1003.2005) | Attitude error on the rotation group, with no singularity at 90 degrees; read it before the drone is ever asked to flip. |
| | D. Mellinger, V. Kumar. *Minimum Snap Trajectory Generation and Control for Quadrotors.* ICRA, 2011. [doi:10.1109/ICRA.2011.5980409](https://doi.org/10.1109/ICRA.2011.5980409) | Why a quadrotor can follow any smooth path in position and yaw, and the position controller that would sit above this attitude loop. |

## How does it know which way is up?

| | Paper | What to take from it for this drone |
| --- | --- | --- |
| **Read first** | R. Mahony, T. Hamel, J.-M. Pflimlin. *Nonlinear Complementary Filters on the Special Orthogonal Group.* IEEE Transactions on Automatic Control, 2008. [doi:10.1109/TAC.2008.923738](https://doi.org/10.1109/TAC.2008.923738) | The filter in `mahony.rs`, with the proof that it converges and the bias estimate this firmware uses. |
| | M. Faessler, A. Franchi, D. Scaramuzza. *Differential Flatness of Quadrotor Dynamics Subject to Rotor Drag for Accurate Tracking of High-Speed Trajectories.* IEEE Robotics and Automation Letters, 2018. [arXiv:1712.02402](https://arxiv.org/abs/1712.02402) | Rotor drag as a linear term in body velocity: the effect that lets an accelerometer see tilt in flight, and the reason the estimate creeps in `derivations/03`. |

## What do the numbers of a drone this size look like?

| | Paper | What to take from it for this drone |
| --- | --- | --- |
| **Read first** | J. Förster. *System Identification of the Crazyflie 2.0 Nano Quadrocopter.* Bachelor thesis, ETH Zurich, 2015. [ETH Research Collection](https://www.research-collection.ethz.ch/handle/20.500.11850/214143) | How to measure thrust, torque, inertia and drag of a 27 g quadcopter with coreless motors: the procedure to copy for every `[measure]` in `params.toml`. |
| | W. Giernacki, M. Skwierczynski, W. Witwicki, P. Wronski, P. Kozierski. *Crazyflie 2.0 Quadrotor as a Platform for Research and Education in Robotics and Control Engineering.* MMAR, 2017. [doi:10.1109/MMAR.2017.8046794](https://doi.org/10.1109/MMAR.2017.8046794) | What a micro quadcopter is used for in teaching, and its measured parameters for comparison. |

## Where does this lead? (roadmap P4 and P5)

| | Paper | What to take from it for this drone |
| --- | --- | --- |
| | J. Eschmann, D. Albani, G. Loianno. *Learning to Fly in Seconds.* 2023. [arXiv:2311.13081](https://arxiv.org/abs/2311.13081) | A learnt low-level controller trained in simulation and run on a Crazyflie's microcontroller: what could replace the PID cascade once the simulator matches the hardware. |
| | J. Chen, C. Yu, Y. Xie, F. Gao, and others. *What Matters in Learning A Zero-Shot Sim-to-Real RL Policy for Quadrotor Control? A Comprehensive Study.* 2024. [arXiv:2412.11764](https://arxiv.org/abs/2412.11764) | Which modelling details decide whether a simulated policy flies; a checklist for `plant.py`. |

## Open-source projects and documentation

| | Project | What to read in it |
| --- | --- | --- |
| **Read first** | [espressif/esp-drone](https://github.com/espressif/esp-drone) and its [documentation](https://docs.espressif.com/projects/espressif-esp-drone/en/latest/) | The design this kit copies: schematic, pin profiles (`Kconfig.projbuild`), motor driver, and the stock firmware flown in Stage 0. GPL-3.0: read it, do not copy it into this repository. |
| | [bitcraze/crazyflie-firmware](https://github.com/bitcraze/crazyflie-firmware) | The firmware ESP-Drone derives from. [`sensfusion6.c`](https://github.com/bitcraze/crazyflie-firmware/blob/master/src/modules/src/sensfusion6.c) is the Mahony filter with the gain used here; the [controller documentation](https://www.bitcraze.io/documentation/repository/crazyflie-firmware/master/functional-areas/sensor-to-control/controllers/) draws the same cascade. |
| | [Bitcraze: PWM to thrust](https://www.bitcraze.io/documentation/repository/crazyflie-firmware/master/functional-areas/pwm-to-thrust/) | Measured thrust against PWM for brushed coreless motors, and the battery-voltage correction this firmware does not have yet. |
| | [okalachev/flix](https://github.com/okalachev/flix) | A complete ESP32 quadcopter firmware kept deliberately short: the best single codebase to read next to this one. |
| | [PX4 controller diagrams](https://docs.px4.io/main/en/flight_stack/controller_diagrams.html) | The full cascade of a production autopilot, to see what sits above an attitude loop. |
| | [Betaflight documentation](https://betaflight.com/docs/wiki) and [Blackbox log viewer](https://github.com/betaflight/blackbox-log-viewer) | Tuning practice from racing drones and the habit of tuning from logs, for the 5-inch stage of the roadmap. |
| | [x-io: Open source IMU and AHRS algorithms](https://x-io.co.uk/open-source-imu-and-ahrs-algorithms/) | Madgwick's filter and report: the common alternative to Mahony, for comparison. |
| | [gym-pybullet-drones](https://github.com/utiasDSL/gym-pybullet-drones) | A reinforcement-learning environment for Crazyflie-class drones, for roadmap P5. |
| | [esp-rs/esp-hal](https://github.com/esp-rs/esp-hal) | The hardware layer under `drone-board` and `drone-fw`. |
