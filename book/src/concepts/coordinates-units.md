# Coordinates and Units

Once you know what every number means, the rest gets easier. This chapter explains the conventions for position, direction and units.

## What Is It?

Every object has a **position**: two numbers `(X, Y)` that give the location of its center in the scene. The point `(0, 0)` is the scene origin, and every other position is a horizontal and vertical distance from it.

## Axis Directions

As in most graphics software and on a screen:

- **Positive X** points **right**.
- **Positive Y** points **down**.

This is the opposite of math graphs, where Y points up. You will see the effect often:

- A falling object's Y value **increases**.
- Gravity is a **positive** number along Y (`[0, 980]`).
- An upward impulse has a **negative** Y: `[800, -200]` means strongly right and slightly up.

## Rotation Direction

Because Y points down, positive rotation looks **clockwise**. `90` is a quarter turn clockwise, and `-90` is a quarter turn counterclockwise.

## Units

| Quantity | Unit |
|---|---|
| Position and size | pixels (scene units) |
| Rotation | degrees |
| Linear velocity | pixels per second |
| Angular velocity | degrees per second |
| Gravity | pixels per second squared |
| Mass | kilograms |
| Time | seconds |

### Pixels and Meters

The physics engine works in meters and the app works in pixels. The conversion is fixed:

> **100 pixels = 1 meter**

So the default gravity of `980` pixels per second squared is Earth's 9.8 meters per second squared. A 100 by 100 pixel cube is a one-meter cube to the physics engine.

> **Why does it matter?** The physics engine simulates objects between roughly 0.1 and 10 meters most accurately. Dividing by 100 keeps typical scene objects in that range. An object thousands of pixels wide is huge to the engine.

## Scene Space and Screen Space

There are two kinds of coordinates:

- **Scene (world) coordinates:** the object's real location. They do not change when the camera moves.
- **Screen coordinates:** where the object appears on the window's pixels. They change with pan and zoom.

The Inspector always shows scene coordinates. The camera only decides which part of the scene is visible and how magnified it is. Zoom ranges from 0.05 to 20 times.

## Step-by-Step Example

1. Create an object and set `Position` to `(0, 0)`. It sits on the origin, on the bright axes.
2. Change `X` to `200`. The object moves right.
3. Change `Y` to `-100`. The object moves up.
4. Set `Rotation` to `45`. The object turns clockwise.

## Common Mistakes

- **An upward impulse pushes the object down:** the Y value must be negative.
- **I entered mass or speeds in meters:** Inspector values are always pixels. Only mass is in kilograms.
- **The angle went past 360:** that is fine. 400 degrees points the same way as 40 degrees.

## See Also

- [Scenes and Objects](scene-objects.md)
