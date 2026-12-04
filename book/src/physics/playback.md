# Play, Pause and Stop

Playback controls start and stop the simulation without risking your scene.

## What Is It?

The simulation has three states:

| State | Meaning |
|---|---|
| **Stopped** | editing mode, no simulation |
| **Playing** | the simulation is running |
| **Paused** | the simulation is frozen and can be advanced with `Step` |

## Why Does It Matter?

A simulation changes positions, rotations and velocities. If it modified your scene permanently, every test run would ruin your layout. Playback keeps the layout and the simulation separate.

## In DMC Studio

Controls are in the `Timeline` panel, and `Space` toggles between Play and Pause.

- `Play`: from Stopped, takes a **snapshot** of the scene, puts the objects in the pose that the keyframes define at frame 0, and starts the simulation. From Paused, it resumes.
- `Pause`: freezes the simulation.
- `Stop`: restores the snapshot, so the scene returns to exactly how it was before `Play`, and resets the time to zero.
- `Step`: advances one step. From Stopped it starts the simulation in the Paused state first.
- `Time`: elapsed simulation time, counted in steps of one sixtieth of a second.

`Play` always starts at time zero, whatever the position of the playhead.

While Playing or Paused:

- Scene editing, tools, keyframe editing and Undo are disabled.
- Selecting in the Hierarchy still works, so you can read live values in the `Inspector` and choose targets for impulses.
- Velocity values in the Inspector show the live state of the simulation.
- Keyframes and timed impulses run along with the physics. See [Combining Physics and Keyframes](../animation/physics-and-keyframes.md).

`Stop` discards the simulation result. A way to keep a simulated layout is not available yet.

## Step-by-Step Example

1. Press `Space`. Objects fall.
2. Press `Space` again to pause, select a cube in the Hierarchy and read its live velocity.
3. Press `Stop`. All objects return to their original positions.

## Common Mistakes

- **I cannot move objects:** the simulation is not stopped. Press `Stop`.
- **My changes disappeared after Stop:** changes made during a simulation are not allowed, and the simulation's own movement is discarded on purpose.
- **Playback ignores the playhead:** `Play` always begins at time zero.

## See Also

- [The Fixed Timestep](fixed-timestep.md)
- [Undo and Redo](../interface/undo-redo.md)
- [Timeline and Keyframes](../animation/timeline-keyframes.md)