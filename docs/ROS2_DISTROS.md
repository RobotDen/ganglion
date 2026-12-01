# ROS 2 distributions

Ganglion doesn't build against ROS 2 or link a ROS 2 client library. On the
robot it uses the `ros2` command-line tool (for example `ros2 topic echo` for
live topic streams) from whichever ROS 2 installation is sourced in the
environment `gang agent` starts in. [ADR-013](adr/ADR-013-rosbridge-over-rclrs.md)
records why: no build-time ROS 2 dependency, so the same binary works with
any distribution. A rosbridge WebSocket transport is planned under the same
decision; it isn't implemented yet.

| Distribution | End of life | Ganglion status |
|---|---|---|
| Lyrical Luth | [May 2031][releases] (2031-05-31) | Expected to work |
| Kilted Kaiju | [December 2026][releases] (2026-12-31) | Expected to work |
| Jazzy Jalisco | [May 2029][releases] (2029-05-31) | Expected to work |
| Humble Hawksbill | [May 2027][releases] (2027-05-31) | Expected to work |
| Rolling Ridley | [None][releases]: rolling development distribution ([REP 2002](https://reps.openrobotics.org/rep-2002/)) | Expected to work |

End-of-life dates are from the official ROS 2 release list,
[`Releases.rst` in ros2/ros2_documentation][releases],
which gives the month for releases still supported. The exact day in
parentheses is from [endoflife.date/ros-2](https://endoflife.date/ros-2). Checked
on 2026-11-30. Distributions already past end of life, such as Iron Irwini
(December 4, 2024), are left out.

## What the status means

- **Tested in CI:** none, currently. No CI workflow (`.github/workflows/`) and
  nothing in `test-harness/` installs ROS 2, uses a ROS 2 container image, or
  sets `ROS_DISTRO`. Tests run on plain Ubuntu and macOS runners, and the
  `gang-ros` unit tests stub out whether the `ros2` CLI is available instead
  of running a real ROS 2 graph. The Docker test harness exercises Ganglion's
  network layer (relays, NAT, firewalls), not ROS 2.
- **Expected to work:** every distribution above. Because Ganglion only calls
  the `ros2` CLI, nothing in it is tied to one distribution, so they all get
  the same status. None is marked unsupported: nothing in the design rules
  one out.

If you run Ganglion against one of these distributions and something
doesn't work, please [open an issue](https://github.com/RobotDen/ganglion/issues)
naming the distribution.

[releases]: https://github.com/ros2/ros2_documentation/blob/rolling/source/Releases.rst
