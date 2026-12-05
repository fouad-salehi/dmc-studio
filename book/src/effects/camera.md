# Camera

The camera decides which part of the scene the audience sees, how large it appears and from what angle. Moving it well is one of the strongest tools for making a scene feel cinematic.

## What Is It?

A scene has exactly one **camera**. Think of it as a movie camera on a stage: it can slide sideways, move closer (zoom), tilt (rotate), follow an actor and shake when something heavy happens. The camera never appears in the final picture; it only chooses the view.

The camera is separate from the editor's own view. While you work, you pan and zoom the editor view freely, and that does not change the scene camera at all.

## Why Does It Matter?

The same scene feels different depending on what the camera does. A slow zoom adds tension, a shake sells an impact, and a camera that follows a falling object keeps the viewer's eyes on the action.

## In DMC Studio

### Selecting the Camera

Click `Camera` at the top of the `Hierarchy` list. The `Inspector` shows the camera settings, and the blue frame in the Viewport becomes bold. The frame shows what the camera sees: a 16:9 rectangle of 1280 by 720 pixels at zoom 1. When the camera is not selected, the frame is drawn faintly so you always know what is in shot.

The camera cannot be deleted or duplicated.

### Properties

| Property | Meaning | Default |
|---|---|---|
| **Position** | where the camera looks (X and Y) | `0, 0` |
| **Zoom** | magnification. `2` shows half the area, twice as large | `1` |
| **Rotation** | tilt in degrees | `0` |
| **Shake Amount** | the strength of the shake, in pixels | `0` |
| **Shake Frequency** | how fast the shake wobbles, in Hz | `12` |
| **Follow Target** | an object the camera follows | `None` |
| **Follow Smoothing** | how lazily the camera follows, in seconds | `0` |

Zoom is limited to 0.05 through 20, and the shake amount cannot be negative.

A positive rotation tilts the camera clockwise, so the world appears to turn counterclockwise.

### Keyframes

Position X, Position Y, Zoom, Rotation and Shake Amount have a `Key` button in the Inspector, just like object properties. You can also add them from the `+ Track` menu in the `Timeline` panel while the camera is selected: `Camera X`, `Camera Y`, `Camera Zoom`, `Camera Rotation` and `Camera Shake`. Their rows are named `Camera / ...`. Everything about keyframes, easing and track controls works the same way. See [Timeline and Keyframes](../animation/timeline-keyframes.md).

Shake Frequency, Follow Target and Follow Smoothing are plain settings and cannot be keyed.

Camera tracks run during `Play` as well, always, because the camera is never part of the physics.

### Shake

The shake moves the camera by a small amount every instant. The result depends only on time, never on chance, so the same shake is exactly the same every time you play or export.

The way to trigger a shake is to key the **amount**: set it to `0` just before the impact, to a high value at the impact, and back to `0` shortly after. A short ramp with `Ease Out` feels like a hit.

The amount is measured in scene pixels, so with a higher zoom the shake looks bigger on screen.

### Follow

When a **Follow Target** is set, the camera's **Position** becomes an offset from that object. `0, 0` means the target sits exactly in the center of the shot, and `0, -100` places the target 100 pixels below the center. Position keyframes still work and move that offset.

**Follow Smoothing** adds lag. At `0` the camera sticks to the target. At `0.3` it trails the target gently, and larger values trail more. The number is roughly how many seconds the camera needs to catch up.

> **Note:** smoothing is applied only during `Play`. When you drag the playhead in edit mode, the camera follows without lag, because a smooth follow depends on the motion that came before.

If you delete the followed object, the camera stops following automatically.

### Camera Preview

Tick `Camera Preview` in the Toolbar to see the scene through the camera. The Viewport shows exactly the camera's frame, with black bars around it where the window shape does not match 16:9. The grid, the selection outlines and the debug overlays are hidden so you see the clean picture.

In preview:

- Tools and the mouse in the Viewport are disabled, since the view belongs to the camera.
- The `Timeline` panel, the playhead and `Play` work as usual.

Untick it to go back to the editing view.

## Step-by-Step Example

1. Press `Play` on the demo scene to see the starting action, then `Stop`.
2. Click `Camera` in the Hierarchy. At frame 0 press `Key` next to `Zoom` (value `1`).
3. Move the playhead to second 3. Set `Zoom` to `1.5` and press `Key`. Right-click the first diamond on `Camera / Camera Zoom` and choose `Ease In Out`.
4. At second 2 key `Amount` as `0`. At second 2.1 set it to `25` and key it. At second 2.8 set it back to `0` and key it.
5. Open the `Timeline`, set a timed impulse at second 2 (see [Combining Physics and Keyframes](../animation/physics-and-keyframes.md)).
6. Tick `Camera Preview` and press `Play`. The camera slowly zooms in, and shakes at the moment of the impact.
7. For a following shot, set `Follow` to the ball, set `Smoothing` to `0.4` and `Position` to `0, 0`, then `Play`.

## Common Mistakes

- **The camera does not seem to move:** in the normal view you are looking through the editor's own camera. Tick `Camera Preview`, or watch the blue frame.
- **No shake appears:** `Amount` is `0` everywhere. The shake only exists where the amount is above zero.
- **The following camera is not centered on the target:** `Position` is not `0, 0`. With a follow target, it is an offset.
- **The follow has no lag when I drag the playhead:** smoothing is only applied during `Play`.
- **Camera keyframes cannot be edited:** the simulation is running. Press `Stop`.
- **The shot looks too close or too far:** zoom is relative to the 1280 by 720 frame. Lower it to show more of the scene.

## See Also

- [Timeline and Keyframes](../animation/timeline-keyframes.md)
- [Easing](../animation/easing.md)
- [Combining Physics and Keyframes](../animation/physics-and-keyframes.md)