# Damping and Gravity

Gravity pulls objects down, and damping slows them down. Together they shape the overall feel of movement.

## What Is It?

- **Gravity** is a constant acceleration applied to every dynamic object.
- **Linear damping** is a drag that slowly reduces an object's speed, like air or water resistance.
- **Angular damping** is the same drag applied to rotation.

## Why Does It Matter?

With no damping, objects keep moving and spinning until something stops them. A little damping makes motion settle naturally, and a lot of it makes objects feel like they move through water or syrup.

## In DMC Studio

### Scene Gravity

A setting of the scene. Select nothing and edit it in the `Inspector`. The default is `(0, 980)` pixels per second squared, which is 9.8 meters per second squared. Set it to `(0, 0)` for a space scene.

### Gravity Scale

A per-object multiplier under `Physics`. `1` is normal, `0.5` is half gravity, `0` makes the object float and negative values make it rise like a balloon.

### Linear Damping

Default `0`.

| Value | Feel |
|---|---|
| `0` | no resistance |
| `0.3` to `1` | thick air |
| `5` or more | underwater |

Damping also lowers the speed an object reaches while falling.

### Angular Damping

Default `0`. A spinning object slowly calms down. If cubes keep spinning too long after a collision, raise it, for example to `1`.

## Step-by-Step Example

1. Add two circles side by side above a ground.
2. Set the second circle's `Linear Damping` to `3`.
3. Press `Play`. The second circle falls noticeably slower.
4. `Stop`, then set the first circle's `Gravity Scale` to `-0.3` and press `Play`. It floats upward.

## Common Mistakes

- **Everything floats:** the scene gravity is zero, or the object's `Gravity Scale` is zero.
- **An object crawls through the air:** damping is too high.
- **Gravity changes have no effect on a kinematic or static body:** gravity only moves dynamic bodies.

## See Also

- [Body Types](body-types.md)
- [Coordinates and Units](../concepts/coordinates-units.md)

## Debugs

- **12/4/2026 - A ball keeps rolling forever on a flat surface:** the physics engine has no rolling resistance, so friction alone never slows a ball that rolls without sliding. Give the ball some `Angular Damping`.