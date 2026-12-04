# Force and Impulse

Forces and impulses are the two ways to push an object. DMC Studio currently supports impulses.

## What Is It?

An **impulse** is an instantaneous change in an object's speed, like a kick or a hammer blow. A **force** is a push that lasts for a duration, like wind or a rocket engine, changing the speed a little every moment.

The relationship:

```
change in velocity = impulse ÷ mass
```

The same impulse affects objects differently: with an impulse of 800, an object of mass `1` gains 800 pixels per second of speed, and an object of mass `4` gains only 200.

## Why Does It Matter?

Impulses are how you trigger action in a scene: an explosion, a strike, a launch. They are also how a cinematic push, such as a powerful shove from the left, is built.

## In DMC Studio

The `Timeline` panel has an **Impulse** row with two numbers, X and Y, and these buttons:

- `Apply to selected`: pushes only the selected object, right now.
- `Apply to all`: pushes every dynamic object, right now.
- `Add at playhead (selected)` and `Add at playhead (all)`: place the push on the timeline so it fires automatically. See [Timed Impulses](../animation/physics-and-keyframes.md).

Details:

- The `Apply` buttons are enabled only while the simulation is running (`Play` or `Pause`).
- Static and kinematic bodies are not affected.
- Impulse values are in kilogram-pixels per second, so for mass `1` the number equals the speed gained in pixels per second.
- The push is applied through the object's center, so it moves the object without making it spin.
- The default is `[800, -200]`: strongly to the right and slightly up, because Y points down.

Force is not available yet. It is planned together with force vectors in the debug view.

## Step-by-Step Example

1. Press `Play` on the demo scene and let the objects settle.
2. Press `Apply to all` with the default impulse. Everything scatters to the right.
3. `Stop`, and set one cube's `Mass` to `4`.
4. `Play` again and press `Apply to all`. The heavy cube moves a quarter as fast as a light one.

## Common Mistakes

- **Nothing happens:** the simulation is stopped, so the buttons are disabled. Or the target is static or kinematic. Or you used `Apply to selected` with nothing selected.
- **An upward push goes down:** the Y value must be negative.
- **Objects fly away too fast:** reduce the numbers, and remember that light objects gain more speed.

## See Also

- [Mass, Friction and Restitution](mass-friction-restitution.md)
- [Coordinates and Units](../concepts/coordinates-units.md)
- [Combining Physics and Keyframes](../animation/physics-and-keyframes.md)