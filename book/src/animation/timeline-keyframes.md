# Timeline and Keyframes

A timeline lets you describe how properties change over time. You set a few important values, called keyframes, and DMC Studio fills in everything between them.

## What Is It?

A **keyframe** is a value a property should have at a specific moment. A **track** is a row of keyframes for one property of one object, such as the Position X of a cube. Between two keyframes the program calculates the in-between values itself, which is called **interpolation**.

An easy comparison: if you tell a friend "be at the door at second 0 and at the window at second 2", you do not describe every step in between. Keyframes work the same way.

## Why Does It Matter?

Keyframes give you exact control over motion that physics alone cannot produce: a fade-out, a slide, a rotation that ends at a precise angle, a color change at the right beat, a camera that pushes in, a light that sweeps across the scene.

## In DMC Studio

The `Timeline` panel is at the bottom of the window.

### Time and Frames

- **FPS** sets how many frames make one second. The default is 30, and the range is 1 to 240.
- **Duration** sets the length of the editable timeline. The default is 5 seconds.
- Time is measured in frames. Every keyframe snaps to a whole frame, so you never end up between two frames.
- The label `Frame 15 / 150   0.50s` shows the current frame, the total frames and the time in seconds.

Changing FPS does not move keyframes that already exist. Only new keyframes snap to the new frame grid.

### The Playhead

The orange vertical line is the **playhead**: the moment you are looking at. Click or drag on the ruler to move it. The objects in the scene, the camera, the effects and the lighting take the pose that the tracks define at that moment, so dragging the playhead plays your animation by hand.

The buttons next to the transport controls jump to the start (`|<`), step one frame back (`<`), step one frame forward (`>`) and jump to the end (`>|`). The `Left` and `Right` arrow keys also step one frame.

Moving the playhead is not recorded in Undo history.

### Creating Keyframes

There are three ways:

- **Inspector:** move the playhead, set a value, then press `Key` next to the property. Press `Unkey` to remove the keyframe at the playhead. Keys are available for an object's Position X and Y, Rotation, Scale X and Y and Opacity, for the camera's Position, Zoom, Rotation and Shake Amount, for the Fade and Flash amounts, and for the Lighting settings.
- **`+ Track` menu:** with an object, the `Camera`, `Effects` or `Lighting` selected, choose a property. A keyframe is created at the playhead with the property's current value. This is the way to key Color R, G and B.
- **Double-click** an empty spot in a track row to add a keyframe at that time.

### Editing Keyframes

- **Click** a diamond to select it (it turns yellow).
- **Drag** a diamond to move it in time. It snaps to frames.
- **Right-click** a diamond to change its easing or delete it.

### Track Controls

Each track row has:

- `Show`: when off, the track is ignored completely.
- `Lock`: when on, the track cannot be edited. Its diamonds turn gray.
- `x`: delete the track (not possible while it is locked).
- `Anim` or `Phys`: only for an object's Position X, Position Y and Rotation. See [Combining Physics and Keyframes](physics-and-keyframes.md).

Track rows are named `Object / Property`. The camera's rows start with `Camera`, the effects' rows with `Effects` and the lighting's rows with `Lighting`.

### How Values Are Calculated

- **Before the first keyframe** the property holds the first keyframe's value.
- **After the last keyframe** it holds the last keyframe's value.
- **Between two keyframes** it moves from one value to the next using the easing of the first keyframe. See [Easing](easing.md).
- Two keyframes can never share the same frame. Placing one on top of another replaces it.

### Duration

Duration limits where you can place keyframes and how far the playhead goes. It does not stop playback: when you press `Play`, the simulation keeps running past the end, and every animated value stays at its last keyframe.

## Step-by-Step Example

1. Create a rectangle and select it.
2. With the playhead at frame 0, press `Key` next to `Opacity`. The value `1` is stored.
3. Drag the playhead to second 2. Set `Opacity` to `0` and press `Key`.
4. Drag the playhead back and forth. The rectangle fades in and out.
5. Press `Play`. The rectangle fades while physics runs.

## Common Mistakes

- **My change disappeared when I moved the playhead:** the property has a track, so the curve takes over. Press `Key` to store the new value.
- **Keyframes cannot be edited:** the simulation is running. Press `Stop`.
- **A keyframe will not move:** the track is locked. Turn off `Lock`.
- **Nothing happens during Play:** the track is hidden (`Show` is off), or it is set to `Phys`.

## See Also

- [Easing](easing.md)
- [Combining Physics and Keyframes](physics-and-keyframes.md)
- [Camera](../effects/camera.md)
- [Fade and Flash](../effects/fade-flash.md)
- [Glow and Shadows](../effects/glow-shadows.md)
- [Transform Tools](../interface/tools.md)