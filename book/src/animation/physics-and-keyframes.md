# Combining Physics and Keyframes

DMC Studio can animate with physics and with keyframes at the same time. You decide, property by property, who is in control.

## What Is It?

Physics moves objects by simulating forces and collisions. Keyframes move them along a path you drew. Combining the two means, for example, that a cube slides sideways exactly as you keyed it while gravity still pulls it down, or that an object fades out with keyframes while physics moves it.

## Why Does It Matter?

Pure physics is hard to direct, and pure keyframes feel lifeless. Mixing them lets you direct the important parts of a shot and leave the rest to realistic simulation.

## In DMC Studio

### Who Controls What

While the simulation runs:

| Property | Controlled by |
|---|---|
| Opacity, Color R, G, B | keyframes, always |
| Position X, Position Y, Rotation | the track's setting: `Anim` (keyframes) or `Phys` (physics) |
| Scale X, Scale Y | not applied during `Play` |

Each Position and Rotation track has an `Anim` / `Phys` button. Click it to switch. `Anim` is the default.

Scale is not applied during `Play` because the size of the collision shape stays fixed while the simulation runs. It still follows keyframes when you move the playhead.

### Axis by Axis

Control is decided per property. If only `Position X` is keyed, keyframes drive X and physics keeps driving Y. The result is a cube that moves sideways along your path and falls under gravity at the same time. Key `Position Y` as well, and the cube follows your path on both axes.

### Collisions Still Apply

An animated object keeps colliding. If it is blocked, it lags behind its curve and tries to catch up. The simulation never lets an animated object pass through a solid wall just because the curve says so.

### Animating Static and Kinematic Bodies

A static or kinematic body with an animated Position or Rotation track moves along its keyframes and pushes dynamic bodies out of the way. This is how you build moving platforms, swinging doors and pushing walls.

### Physics Takes Over

A track set to `Phys` is ignored during `Play`, but it still works when you move the playhead. A hidden track (`Show` off) is ignored in both cases.

### Timed Impulses

The `Impulses` lane at the bottom of the timeline holds pushes that fire automatically at a chosen moment.

- Set the values in the `Impulse` fields, move the playhead to the right frame and press `Add at playhead (selected)` or `Add at playhead (all)`.
- During `Play`, each impulse fires when playback reaches its time. It affects dynamic bodies only.
- Right-click an orange marker to delete it. Hover over it to see its value and target.
- Deleting an object removes its impulses. Duplicating an object copies its tracks but not its impulses.

### Start of Playback

`Play` always starts at time zero. At that moment the scene takes the pose of the keyframes at frame 0. `Stop` brings back the layout you had before `Play`.

## Step-by-Step Example

1. Place a cube above a ground. Select the cube.
2. At frame 0 press `Key` next to `Position`. This keys X and Y.
3. Move the playhead to second 2, drag the cube 300 units to the right, and press `Key`.
4. In the cube's `Position Y` track click `Anim` so it shows `Phys`. Keep `Position X` on `Anim`.
5. Press `Play`. The cube slides to the right along its keyframes and falls under gravity.
6. `Stop`. Move the playhead to second 1, set the `Impulse` to `0, -600` and press `Add at playhead (selected)`.
7. Press `Play`. One second in, the cube is kicked upward.

## Common Mistakes

- **The object ignores my keyframes during Play:** the track is set to `Phys`, the track is hidden, or the property is Scale.
- **The object keeps falling although I keyed its position:** only Position X is keyed, so physics still controls Y. Key Y too, or lower `Gravity Scale`.
- **The animated object stops against another object:** this is expected. Collisions still apply.
- **An impulse does nothing:** the target is not a dynamic body, or the impulse sits after the moment you stopped watching.

## See Also

- [Timeline and Keyframes](timeline-keyframes.md)
- [Force and Impulse](../physics/impulse.md)
- [Body Types](../physics/body-types.md)