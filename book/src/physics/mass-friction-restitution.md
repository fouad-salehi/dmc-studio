# Mass, Friction and Restitution

These three properties decide how heavy an object is, how it grips surfaces and how it bounces.

## What Is It?

- **Mass** is how much matter the object has, in kilograms. A heavier object is harder to accelerate.
- **Friction** is resistance to sliding along a surface.
- **Restitution** is how much of an impact's speed is returned as a bounce.

## Why Does It Matter?

These values separate a heavy stone from a rubber ball, and ice from sandpaper. They are the main tools for making motion feel right.

## In DMC Studio

Open `Inspector`, then `Physics`.

### Mass

Default `1.0`. In collisions, a heavier object pushes a lighter one more than it is pushed back. For an impulse, the change in speed is `impulse ÷ mass`, so the same push moves a heavy object less.

> **Mass does not change how fast things fall.** Gravity accelerates every object equally, so a heavy cube and a light cube dropped together land together. Mass matters in collisions and impulses.

Values below `0.001` are treated as `0.001`.

### Friction

Default `0.5`. Zero is like ice, `0.5` is ordinary and `1` or more is like rubber. For a contact between two objects, the engine uses the **average** of both objects' friction, so the ground matters as much as the cube.

### Restitution

Default `0.2`. Zero means no bounce, `1` means the object returns with its full speed, and values above `1` add energy so each bounce gets higher. As with friction, a contact uses the **average** of both objects.

## Recipes

| Look | Friction | Restitution |
|---|---|---|
| Heavy matte cube | `0.6` | `0.05` |
| Bouncy ball | `0.5` | `0.8` |
| Object on ice | `0.05` | `0.1` |

## Step-by-Step Example

1. Add `+ Ground` and a circle above it.
2. Set the circle's `Restitution` to `0.9` and press `Play`. It bounces, but not high.
3. `Stop`, select the ground and set its `Restitution` to `0.9` too. Press `Play`. The bounces are now much higher.

## Common Mistakes

- **A ball with restitution 0.9 barely bounces:** the ground has restitution `0`, so the contact uses the average, `0.45`. Raise the ground's value too.
- **An object slides forever:** both objects have very low friction. Raise one of them.

## See Also

- [Body Types](body-types.md)
- [Force and Impulse](impulse.md)
