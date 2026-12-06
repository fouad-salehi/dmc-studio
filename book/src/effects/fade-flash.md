# Fade and Flash

Fade and Flash cover the whole picture with a color for a moment. Fades open and close a scene, and a flash makes an impact feel blinding.

## What Is It?

A **fade** covers the picture with a color, usually black. At `0` you see the scene, at `1` you see only the color, and values in between mix the two. A **flash** works the same way but is used for a short burst, usually white, like a camera flash or a lightning strike.

Both are drawn over the finished picture, after the objects and the particles.

## Why Does It Matter?

A scene that starts and ends with a smooth fade feels finished. A one-frame flash on an explosion sells the force of the blast far more than the explosion alone.

## In DMC Studio

### The Effects Entry

Click `Effects` in the `Hierarchy`, just under `Camera`. The `Inspector` shows two groups:

| Setting | Meaning | Default |
|---|---|---|
| **Fade Amount** | how much of the picture is covered, from 0 to 1 | `0` |
| **Fade Color** | the color that covers it | black |
| **Flash Amount** | how much of the picture is covered, from 0 to 1 | `0` |
| **Flash Color** | the color that covers it | white |

Both amounts have a `Key` button, so you can animate them on the timeline. You can also add them from the `+ Track` menu while `Effects` is selected: `Fade` and `Flash`. Their rows are named `Effects / Fade` and `Effects / Flash`. Colors cannot be keyed.

`Effects` cannot be deleted or duplicated.

### Where You See Them

Fade and flash show only in `Camera Preview`. In the normal editing view the scene stays uncovered, so you can keep working on it. They cover the camera frame only, so the black bars around the frame stay black.

### Drawing Order

From the bottom up: objects, particles, flash, fade, black bars. The fade is drawn last, so a fade to black hides a flash that is still going.

### During Play

Effects tracks always run during `Play`, like the camera tracks. `Play` starts at time zero.

## Step-by-Step Example

**Fade in at the start and fade out at the end:**

1. Select `Effects`. At frame 0 set `Fade Amount` to `1` and press `Key`.
2. Move the playhead to second 1. Set `Fade Amount` to `0` and press `Key`. Right-click the first diamond and choose `Ease Out`.
3. Move the playhead to second 4. Set the amount to `0` and press `Key`.
4. Move the playhead to second 5. Set the amount to `1` and press `Key`.
5. Tick `Camera Preview` and press `Play`. The scene fades in and fades out.

**A flash on an explosion at second 3:**

1. Place an `Explosion` emitter and press `At playhead` for it with the playhead at second 3.
2. With `Effects` selected, key `Flash Amount` as `0` at frame 89 (just before the blast).
3. Key it as `1` at frame 90 (second 3).
4. Key it as `0` about 10 frames later, with `Ease Out` on the second key.
5. Add a camera shake at the same moment. See [Camera](camera.md).

## Common Mistakes

- **Nothing happens:** the effects are drawn only in `Camera Preview`. Tick it.
- **The flash never goes away:** a flash stays at its last keyed value. Add a key that returns it to `0`.
- **The fade color is wrong:** the color is a separate setting. Change `Fade Color` in the Inspector.
- **The black bars changed color:** they do not. The effects cover only the camera frame.
- **I cannot edit the keys:** the simulation is running. Press `Stop`.
- **A value above 1 or below 0 does nothing extra:** amounts are limited to the range 0 to 1.

## See Also

- [Camera](camera.md)
- [Particles](particles.md)
- [Timeline and Keyframes](../animation/timeline-keyframes.md)