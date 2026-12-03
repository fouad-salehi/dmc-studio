# Visual Debugging

Debug overlays draw physics information on top of the scene, so you can see what the simulation is doing.

## What Is It?

Normally you see only the final picture. Debug overlays show what is behind it: the collision shapes, the direction and speed of motion, and the points where objects touch.

## Why Does It Matter?

When something behaves strangely, an overlay usually shows why: an object that looks like it is touching another but is not, a body that is secretly static, or a speed much higher than you expected.

## In DMC Studio

Three checkboxes in the Toolbar, under `Debug`:

### Shapes

Outlines of every collision shape, colored by body type:

| Color | Body type |
|---|---|
| Gray | Static |
| Green | Dynamic |
| Yellow | Kinematic |

For circles, a line from the center shows the current rotation. Off by default.

### Velocity

A light-blue arrow on each moving object. The arrow shows where the object would be in a quarter of a second at its current speed, so a longer arrow means a faster object. Objects that are almost still show no arrow. On by default.

### Contacts

A red dot at each point where two objects touch. On by default.

## Step-by-Step Example

1. Turn on `Shapes` and press `Play` on the demo scene.
2. Watch the colors: the ground is gray and the cubes are green.
3. Press `Apply to all` and watch the blue arrows grow.
4. Pause and look for red dots where the cubes rest on the ground.

## Common Mistakes

- **I see no arrows:** objects are almost still, or `Velocity` is off.
- **I see no red dots:** `Contacts` is off, or the objects are not touching.

## See Also

- [Body Types](body-types.md)
- [Force and Impulse](impulse.md)
