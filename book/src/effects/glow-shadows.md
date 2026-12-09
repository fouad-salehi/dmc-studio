# Glow and Shadows

Shadows give objects weight, and glow makes bright things look like they give off light. Together they add depth to a flat scene.

## What Is It?

A **shadow** is a soft dark copy of an object, shifted away from the light and drawn behind the object. A **glow** is a soft halo of the object's own color around it, as if it were shining.

An easy comparison: a cube standing on a table casts a soft dark patch next to it, and a lit candle has a warm halo around the flame.

## Why Does It Matter?

A cube with a soft shadow looks like it sits in the scene instead of floating on top of it. A spark or a fireball with a halo looks hot and bright. Both cost no extra work: you set a few numbers once.

## In DMC Studio

### The Lighting Entry

Click `Lighting` in the `Hierarchy`, below `Effects`. The `Inspector` shows the scene's light:

| Setting | Meaning | Default |
|---|---|---|
| **Shadow Opacity** | how dark the shadows are, from 0 to 1. `0` turns shadows off | `0.5` |
| **Shadow Angle** | the direction the shadows fall, in degrees. `0` is right and `90` is down | `70` |
| **Shadow Distance** | how far a shadow is shifted from its object, in pixels | `18` |
| **Shadow Softness** | how wide the soft edge is, in pixels | `14` |
| **Glow Boost** | a multiplier for every glow in the scene, from 0 to 3 | `1` |

All five have a `Key` button, so you can animate them. You can also add them from the `+ Track` menu while `Lighting` is selected. Their rows are named `Lighting / Shadow Angle` and so on. Turning the `Shadow Angle` over time makes the light appear to move across the scene.

`Lighting` cannot be deleted or duplicated.

### Shadows

Every shape object casts a shadow by default. Untick `Casts Shadow` in an object's Inspector to turn it off for that object. Particle emitters and text objects never cast shadows.

Shadows are drawn just before the object that casts them. That means a shadow falls on everything that appears **earlier** in the Hierarchy list, such as a ground, and stays under its own object. Objects that appear later in the list are drawn over it.

The shadow is black, so it is only visible on top of something lighter. On the pure black background of the demo scene you see shadows only where they land on a gray ground.

The opacity of an object also fades its shadow: a half-transparent object casts a half-strength shadow.

### Glow

Every object and every particle emitter has a **Glow** value from 0 to 2. The default is `0`, which means no glow. A value of `1` makes a clear halo, and `2` makes a large bright one.

- For a shape object, the halo has the object's own color and grows outward from its edge. A rectangle gets a rectangular halo and a circle gets a round one.
- For a text object, the halo is a soft, slightly larger copy of the text in the text's color. See [Text](text.md).
- For an emitter, each particle gets a round halo in its own color. `Sparks` and `Explosion` have glow by default, and `Dust`, `Smoke` and `Debris` have none.
- The scene's `Glow Boost` multiplies all of them. Set it to `0` to switch every glow off at once, or key it up for a moment to make the whole scene flare.

Glow is best on a dark background, where the soft halo stands out.

### Where You See Them

Shadows and glow show in the normal editing view and in `Camera Preview`.

### During Play

The `Lighting` tracks always run during `Play`, like the camera and effects tracks. `Play` starts at time zero.

## Step-by-Step Example

**A cube with a shadow on the ground:**

1. Press `+ Ground`, then `+ Rectangle` and drag the rectangle so it stands above the ground. Make sure the ground appears **before** the rectangle in the Hierarchy list.
2. Press `Play`. Notice the soft shadow next to the cube as it falls and lands.
3. Select `Lighting` and set `Shadow Distance` to `40` and `Shadow Softness` to `30` for a longer, softer shadow.
4. At frame 0 key `Shadow Angle` as `30`. At second 4 key it as `150`. Drag the playhead and watch the light sweep from one side to the other.

**A glowing fireball:**

1. Select a circle, color it orange and set its `Glow` to `1`.
2. Add an `Explosion` emitter and press `At playhead` for it at second 2.
3. Select `Lighting`. Key `Glow Boost` as `1` at second 1.9, as `3` at second 2, and back as `1` at second 2.6.
4. Tick `Camera Preview` and press `Play`. The ball and the particles flare together at the moment of the blast.

## Common Mistakes

- **I do not see any shadow:** the background is black and the shadow is black too. Put the object over a lighter object, such as a gray ground.
- **The shadow is hidden by the ground:** the ground appears after the object in the list, so it is drawn over the shadow. Move the ground earlier in the Hierarchy, or add it first.
- **There is no glow:** the object's `Glow` is `0`, or `Glow Boost` is `0`.
- **The glow looks muddy on a light background:** the halo is semi-transparent. Glow works best on dark backgrounds.
- **A shadow stays after I set Shadow Opacity to 0 on one object:** `Shadow Opacity` is scene-wide. Untick `Casts Shadow` on that object instead.
- **Keyframes cannot be edited:** the simulation is running. Press `Stop`.

## See Also

- [Particles](particles.md)
- [Text](text.md)
- [Fade and Flash](fade-flash.md)
- [Scenes and Objects](../concepts/scene-objects.md)