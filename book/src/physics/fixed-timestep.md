# The Fixed Timestep

The physics advances in equal slices of time, no matter how fast the screen redraws.

## What Is It?

The simulation moves forward in steps of exactly `1/60` of a second. If the screen draws 144 frames per second or only 30, each physics step is still the same size. A bookkeeping value called the **accumulator** collects real elapsed time and spends it in whole steps.

## Why Does It Matter?

Physics with a variable step size is unstable: fast objects can tunnel through thin walls, stacks jitter and results change from run to run. A fixed step keeps simulations stable and repeatable on the same machine, which also prepares the project for rendering and exporting consistent animations.

## In DMC Studio

Every frame:

1. The real time since the last frame (at most 0.25 seconds) is added to the accumulator.
2. While the accumulator holds at least one step, the physics advances one step and the accumulator shrinks.
3. At most 5 steps run per frame.

If a frame needs more than 5 steps, the extra time is dropped. The simulation then runs slower than real time instead of freezing the app.

The `Step` button advances exactly one step, which is useful for studying a collision frame by frame.

The screen currently shows the latest step directly, with no smoothing between steps.

## Step-by-Step Example

1. Press `Play` and then `Pause` as objects fall.
2. Press `Step` repeatedly. Each press moves the objects by one sixtieth of a second, so the `Time` display grows by about 0.017 seconds per press (it is rounded to two decimals).

## Common Mistakes

- **The simulation looks like slow motion with many objects:** the app cannot keep up with 60 steps per second. Run it with `cargo run --release`.
- **I expected to change the step size:** it is a constant for now.

## See Also

- [Play, Pause and Stop](playback.md)
- [Visual Debugging](debugging.md)


## Debugs

- **12/3/2026 - A fast or heavy object passes through the ground:** in one step the object moved farther than the ground is thick. Use a thicker ground, because a thin ground is easy to skip over. DMC Studio also enables continuous collision detection (CCD) for every body, which checks the whole path of a step and prevents most of these cases.
