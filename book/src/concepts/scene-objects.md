# Scenes and Objects

Everything on the screen is built from two concepts: **scenes** and **objects**.

## What Is It?

A **Scene** is a container that holds all objects and global settings such as gravity, the camera, the effects and the lighting. An **Object** is anything you place in the scene: a cube, a ball, a ground, a piece of text.

An easy comparison: the scene is a theater stage, and objects are the actors and props. Gravity is the law of physics for that whole world.

## What Does an Object Have?

| Part | Description |
|---|---|
| **Name** | only for identification in the Hierarchy |
| **Visible** | when off, the object is not drawn and cannot be selected by clicking |
| **Transform** | position, rotation and scale |
| **Shape** | geometry: rectangle or circle |
| **Physics** | physical behavior (mass, friction, body type and more) |
| **Color** | color and opacity |
| **Glow** | a soft halo of the object's color, from 0 (none) to 2 |
| **Casts Shadow** | whether the object throws a soft shadow. On by default |

Each object also has a unique **ID**, created automatically and not shown. The app uses it to tell objects apart even when two objects share a name.

## Kinds of Objects

Most objects are plain shapes. Two special kinds add one extra section to the Inspector:

- **Particle emitters** release particles. See [Particles](../effects/particles.md).
- **Text objects** draw words and can reveal them over time. See [Text](../effects/text.md).

Both kinds take no part in physics. They never fall and never collide, although their position and rotation can be keyed.

## Transform

Three values that decide where an object is and how it is posed:

- **Position:** the location of the object's center (X and Y).
- **Rotation:** rotation around the center, in degrees.
- **Scale:** magnification along X and Y. `1` is the original size and `2` is double.

## Shape

- **Rectangle:** two `Size` numbers (width and height). Default 100 by 100.
- **Circle:** one `Radius` number. Default 50.

### Size Versus Scale

The final size is what you see on screen, and it is the product of the two:

> **Final size = Shape size × Scale**

A 100 by 100 rectangle with scale `(2, 1)` becomes 200 by 100 pixels. The physics engine sees the same final size, so collisions match the shape you see.

> **For circles:** only the X scale applies, so a circle always stays a circle and never becomes an ellipse.

A text object has no `Size` in the Shape section. Its size is set by the text's own `Size` setting.

## Color

Color has four components: red, green, blue and **opacity** (alpha). You pick it with the color box in the Inspector. Zero opacity makes the object invisible, but it still exists and still collides.

## Glow and Shadow

`Glow` and `Casts Shadow` control how the object looks in the light of the scene. The scene's `Lighting` entry decides the direction and strength of the shadows and a global boost for every glow. See [Glow and Shadows](../effects/glow-shadows.md).

## Drawing Order

Objects are drawn in the order of the Hierarchy list: **lower items in the list are drawn over higher ones**. When two objects overlap, a click selects the upper one. Each object's shadow is drawn just before the object, so it falls on everything above it in the list.

## Scene Gravity

Gravity is a setting of the scene, not of an object. To see it in the Inspector, select nothing. The default is `(0, 980)`: no horizontal pull and 980 pixels per second squared downward. Set it to zero and objects float like in space.

## The Special Entries

Besides objects, the Hierarchy has three fixed entries that belong to the scene and cannot be deleted or duplicated:

- `Camera`: the viewpoint. See [Camera](../effects/camera.md).
- `Effects`: fade and flash. See [Fade and Flash](../effects/fade-flash.md).
- `Lighting`: shadows and the glow boost. See [Glow and Shadows](../effects/glow-shadows.md).

## Step-by-Step Example

1. Create a rectangle and set `Size` to `100, 100`.
2. Set `Scale X` to `3`. The rectangle becomes 300 by 100.
3. With nothing selected, set gravity `Y` to zero and press `Play`. The rectangle does not fall.
4. Press `Stop` and set gravity back to `980`.

## Common Mistakes

- **The object is invisible:** `Visible` is off, the opacity is zero or it is outside the camera view (the `F` key moves the camera to the selected object).
- **A circle does not change with Y scale:** by design. The X scale defines the radius.
- **No shadow appears:** shadows are black, so they show only on lighter things. See [Glow and Shadows](../effects/glow-shadows.md).

## See Also

- [Coordinates and Units](coordinates-units.md)
- [Transform Tools](../interface/tools.md)