# Particles

Particles are hundreds of tiny shapes that appear, move and fade away together. They create dust, sparks, smoke, explosions and flying debris.

## What Is It?

A **particle** is a tiny short-lived shape. An **emitter** is the place where particles are born. You do not animate each particle by hand. You describe how the emitter should behave, such as how many particles, how fast, in which direction and for how long, and DMC Studio produces the whole cloud.

An easy comparison: an emitter is a fountain. You choose the nozzle, the pressure and the angle, and the water draws the picture.

## Why Does It Matter?

Particles give a scene energy and detail that solid objects cannot. A cube hitting the ground feels heavier with a puff of dust, and an impact feels bigger with a burst of sparks.

## In DMC Studio

### Creating an Emitter

Open `+ Emitter` in the `Hierarchy` panel and pick a preset. An orange circle appears at the center of the view. That circle is the emitter. Move it with the usual tools to where the particles should come from.

The emitter is an ordinary object, so you can select it, move it, rotate it, duplicate it, delete it and key its Position and Rotation on the timeline.

### Presets

| Preset | Mode | Look |
|---|---|---|
| **Dust** | Stream | soft, slow, drifting puffs |
| **Sparks** | Burst | fast, bright, glowing, falling quickly |
| **Explosion** | Burst | a glowing fireball that flies out in every direction |
| **Smoke** | Stream | large, dark, rising clouds that grow as they fade |
| **Debris** | Burst | spinning gray chunks that fall |
| **Custom** | Stream | a neutral starting point |

Choosing a preset in the Inspector replaces the settings with that preset's values, but keeps the `Start` time and the `Seed`. Choosing `Custom` keeps all your current values and only changes the label. The preset name shows where the settings started from. It does not change when you edit values afterward.

### Modes

- **Stream:** particles are born continuously at a steady `Rate` per second, starting at `Start`. They keep coming for `Duration` seconds. A `Duration` of `0` means endless.
- **Burst:** a fixed `Count` of particles is born all at once at `Start`.

### Settings

| Setting | Meaning |
|---|---|
| **Start** | the moment on the timeline when emission begins, in seconds |
| **Rate** | particles per second (Stream only). Up to 2000 |
| **Duration** | how long a stream runs (Stream only) |
| **Count** | how many particles (Burst only). Up to 4000 |
| **Lifetime** | how long each particle lives, in seconds |
| **Lifetime Variation** | from 0 to 1. Higher values make some particles live shorter |
| **Speed** | the starting speed, in pixels per second |
| **Speed Variation** | from 0 to 1. Higher values make some particles start slower |
| **Angle** | the direction, in degrees. `-90` is up |
| **Spread** | the width of the cone the particles fly in, in degrees. `360` goes in all directions |
| **Gravity** | the pull on the particles, in pixels per second squared. Positive pulls down, negative pushes up |
| **Drag** | air resistance. `0` means none |
| **Size Start** and **Size End** | the size at birth and at the end of life, in pixels |
| **Size Variation** | from 0 to 1. Higher values make some particles smaller |
| **Spin** | rotation speed of square particles, in degrees per second |
| **Glow** | from 0 to 2. Gives each particle a soft halo of its own color. See [Glow and Shadows](glow-shadows.md) |
| **Shape** | `Circle` or `Square` |
| **Color Start** and **Color End** | the color at birth and at the end of life, including opacity |
| **Seed** | the number that decides all the randomness |

The direction is the `Angle` plus the emitter's own rotation, so rotating the emitter turns the whole spray.

A particle fades from the start color to the end color over its life. Setting the end opacity to `0` makes particles disappear smoothly.

### Timing

`Start` is a time on the timeline. The button `At playhead` next to it copies the position of the orange playhead into `Start`, so you can find the right moment by eye and then lock it in.

During `Play`, particles follow the simulation time. When the simulation is stopped, they follow the playhead, so dragging the playhead shows the particles at that moment, forward and backward. Nothing is recorded or simulated step by step, which means the same scene always produces exactly the same particles.

### Seed

The seed decides the randomness: which direction, speed and size each particle gets. The same seed always gives the same result. A duplicated emitter has the same seed, so it produces identical particles. Change the `Seed` to get a different pattern.

### Moving Emitters

A particle starts at the place where the emitter was when the particle was born, and then moves on its own. If you key the emitter's Position, a trail of particles is left behind along its path. Particles do not follow the emitter after they are born.

### Particles and Physics

- Particles do not collide with anything and do not push anything.
- They ignore the scene gravity. Each emitter has its own `Gravity` setting.
- The emitter itself is not affected by physics. It never falls, and it does not collide with or push other objects, even if its body type is set to `Dynamic`.
- Particles are drawn above the objects.

### Showing and Hiding the Marker

The orange circle is only a handle for editing. It is not drawn in `Camera Preview`. Turn off `Visible` in the Inspector to hide it in the editing view too, while the particles stay. You can still select the emitter from the Hierarchy.

### Limits

An emitter shows at most 4000 particles at once. If you ask for more, the oldest ones are dropped. Lower the `Rate`, the `Lifetime` or the `Count` if the scene feels slow.

## Step-by-Step Example

1. Add a ground and a cube above it, and press `Play` to check the fall.
2. In `Hierarchy` open `+ Emitter` and choose `Sparks`. Move the orange circle to where the cube will land.
3. Move the playhead to the moment the cube hits the ground (look at the `Time` while playing) and press `At playhead` next to `Start`.
4. Drag the playhead across that moment to preview the sparks. Raise `Spread` to `180` for a wider fan.
5. Add a second emitter, `Dust`, at the same spot and use `At playhead` for it too.
6. Tick `Camera Preview` and press `Play`. The marker disappears and you see only the sparks and the dust.

## Common Mistakes

- **I see no particles:** the playhead is before `Start`, or the particles have already lived out their `Lifetime`. Drag the playhead just past `Start`.
- **Only a dot appears at the first frame:** a particle at age zero has just been born. Move the playhead a little forward.
- **A stream stops:** `Duration` is not `0`. Set it to `0` for an endless stream.
- **Two emitters look identical:** they share a `Seed`. Change one of them.
- **The orange circle shows in my final picture:** use `Camera Preview`, or turn off `Visible`.
- **Particles pass through the ground:** they have no collisions. Use a short `Lifetime`, or shape them with `Gravity` and `Drag`.
- **The scene is slow:** too many particles at once. Reduce `Rate` or `Lifetime`.
- **There is no glow around the particles:** `Glow` is `0` for that emitter, or the scene's `Glow Boost` is `0`.

## See Also

- [Camera](camera.md)
- [Glow and Shadows](glow-shadows.md)
- [Timeline and Keyframes](../animation/timeline-keyframes.md)
- [Force and Impulse](../physics/impulse.md)