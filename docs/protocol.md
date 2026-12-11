# Protocol

Commands and telemetry between the ground station and our firmware. One frame per UDP datagram,
to and from port 2391 on the drone (192.168.4.1). All multi-byte fields are little-endian.
The frames are pinned by [`fixtures/proto.json`](../fixtures/proto.json), which
`sim/src/drone_sim/proto.py` writes and `firmware/drone-proto` tests against.

This is not the stock firmware's protocol (CRTP on port 2390). The two do not interoperate.

## Frame

| Offset | Size | Field |
| --- | --- | --- |
| 0 | 1 | magic `0xD7` |
| 1 | 1 | frame type |
| 2 | 2 | sequence number |
| 4 | n | payload |
| 4 + n | 2 | CRC-16/CCITT-FALSE (polynomial 0x1021, start 0xFFFF) of everything before |

A frame with a bad magic, checksum, type or length is counted and dropped. Nothing is
retransmitted: setpoints are sent 50 times a second and a lost one does not matter; a stop is
sent five times.

## Ground station to drone

| Type | Name | Payload | Answer |
| --- | --- | --- | --- |
| `0x01` | setpoint | throttle u16 (thousandths of full thrust), roll i16 (0.01 degree, left side up positive), pitch i16 (0.01 degree, nose down positive), yaw rate i16 (0.1 degree/s, counter-clockwise positive) | none |
| `0x02` | arm | key u16 = `0xA55A` | ack |
| `0x03` | stop | none | ack |
| `0x04` | motor test | mask u8 (bit 0 = M1), duty u16 (thousandths), duration u16 (ms, cut to 3000) | ack |
| `0x05` | throttle cap | u16 (thousandths) | ack |
| `0x06` | ping | none | ack |

The setpoint is also the heartbeat: 200 ms without one is a lost link. Roll and pitch are
clamped to 25 degrees, yaw rate to 180 degrees/s, in the firmware.

## Drone to ground station

Sent to whoever sent the last valid frame.

**Ack `0x82`**: command type u8, command sequence u16, code u8.

| Code | Meaning |
| --- | --- |
| 0 | ok |
| 1 | calibrating: the gyro has not been still for 1.5 s yet |
| 2 | throttle high |
| 3 | not level (over 10 degrees) |
| 4 | moving (over 10 degrees/s) |
| 5 | IMU fault |
| 6 | battery low (under 3.5 V) |
| 7 | no setpoint arriving |
| 8 | busy: not possible in the current state |
| 9 | bad value |

**Telemetry `0x81`**, 50 Hz, 33 bytes of payload:

| Offset | Type | Field |
| --- | --- | --- |
| 0 | u32 | milliseconds since boot |
| 4 | u8 | state: 0 calibrating, 1 disarmed, 2 armed, 3 failsafe, 4 motor test |
| 5 | u8 | why it last disarmed: 0 boot, 1 command, 2 link loss, 3 tilt, 4 IMU fault, 5 battery |
| 6 | u8 | flags: bit 0 mixer saturated, bit 1 link alive, bit 2 IMU healthy, bit 3 battery low |
| 7 | 3 x i16 | roll, pitch, yaw, 0.01 degree |
| 13 | 3 x i16 | body rates, 0.1 degree/s |
| 19 | 4 x u16 | motor duty M1 to M4, thousandths |
| 27 | u16 | battery, mV (0 = not measured) |
| 29 | u16 | throttle cap in force |
| 31 | u16 | duration of the last control tick, microseconds |

## Example

Arm, sequence 7: `d7 02 07 00 5a a5 70 73`.
