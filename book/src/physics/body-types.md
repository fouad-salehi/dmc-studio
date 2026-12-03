# Body Types

Every object has a body type that decides how it takes part in the physics simulation.

## What Is It?

A body type answers two questions: does this object move, and what moves it?

| Type | Moves? | Affected by gravity and collisions? | Typical use |
|---|---|---|---|
| **Static** | never | no | ground, walls, platforms |
| **Dynamic** | yes | yes | cubes, balls, debris |
| **Kinematic** | along a path you set | no | moving platforms, spinning blades |

## Static

A static body never moves, as if it were infinitely heavy. Velocity, damping and mass have no effect on it. Its friction and restitution still matter, because they decide how other objects slide and bounce off it.

## Dynamic

The default type. A dynamic body is fully simulated: gravity pulls it, impulses push it and collisions change its motion.

## Kinematic

A kinematic body moves exactly at its `Linear Velocity` and `Angular Velocity` and ignores gravity and collisions. It pushes dynamic bodies out of the way, and nothing can push it. A kinematic body with angular velocity `90` turns a quarter turn per second and knocks away whatever it meets.

## In DMC Studio

Open `Inspector`, then `Physics`, then `Body Type`. The `+ Ground` button creates a static body, drawn in gray.

## Step-by-Step Example

1. Add `+ Ground`.
2. Add a rectangle for the platform, set its `Scale X` to `3` and its `Body Type` to `Kinematic`, and place it above the ground.
3. Set the platform's `Linear Velocity` to `100, 0`.
4. Add a second rectangle on top of the platform and set its `Friction` to `0.8`.
5. Press `Play`. The platform slides right at 100 pixels per second and carries the cube.

## Common Mistakes

- **The object does not fall:** its body type is `Static` or its `Gravity Scale` is `0`.
- **The object falls through the world:** nothing static is below it. Add a ground.
- **A kinematic object just sits there:** gravity does not move it. Give it a velocity.

## See Also

- [Mass, Friction and Restitution](mass-friction-restitution.md)
- [Damping and Gravity](damping-gravity.md)
