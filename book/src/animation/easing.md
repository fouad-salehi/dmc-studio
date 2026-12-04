# Easing

Easing decides how a value travels from one keyframe to the next: steadily, with a slow start, with a bounce, and so on.

## What Is It?

Between two keyframes a value could change at a constant speed, but real motion rarely does. A car speeds up and slows down, and a ball bounces. An **easing** is a curve that reshapes the speed of the change without changing where it starts and ends.

## Why Does It Matter?

The same two keyframes feel completely different with different easings. A smooth ease makes motion feel natural, and a bounce or a spring adds personality.

## In DMC Studio

Every keyframe has an easing. It controls the segment **from that keyframe to the next one**. The default is `Linear`.

Right-click a keyframe diamond in the `Timeline` panel and pick one from the list.

| Easing | Feel |
|---|---|
| **Linear** | constant speed |
| **Ease In** | starts slowly, then speeds up |
| **Ease Out** | starts fast, then slows down |
| **Ease In Out** | slow start and slow end |
| **Cubic** | like Ease In Out, with a stronger acceleration |
| **Back** | overshoots the target a little, then settles back |
| **Elastic** | swings past the target and wobbles like a spring |
| **Bounce** | reaches the target, then bounces back toward the start and settles |

Every easing starts exactly at the first value and ends exactly at the second value.

### Overshoot

`Back` and `Elastic` go beyond the target value on the way. For Position and Rotation that is exactly the effect you want. For Opacity and Color, values are limited to the range 0 to 1, so the overshoot is cut off and the value stays flat for a moment.

### The Last Keyframe

The easing of the last keyframe on a track has no effect, because there is no next keyframe.

## Step-by-Step Example

1. Select a rectangle. Key `Position Y` at frame 0 with the current value.
2. Move the playhead to second 2, drag the rectangle down by 200 units and key `Position Y` again.
3. Drag the playhead back and forth. The motion is linear.
4. Right-click the first diamond and choose `Bounce`. Drag the playhead again. The rectangle lands and bounces.

Do not press `Play` for this test: with gravity on, physics also moves the rectangle. See [Combining Physics and Keyframes](physics-and-keyframes.md).

## Common Mistakes

- **Changing the easing of the last keyframe does nothing:** the easing belongs to the segment after the keyframe. Change the one before it.
- **Opacity looks stuck with Elastic:** the overshoot is clamped to the range 0 to 1.
- **A keyframe does not respond to right-click:** the simulation is running, or the right-click missed the diamond.

## See Also

- [Timeline and Keyframes](timeline-keyframes.md)