# Your First Five Minutes

This walkthrough builds and runs a small physics scene without any theory. Later chapters explain what each step meant.

## 1. Run the Demo Scene

When the app opens you see a ready-made scene: a gray ground, two cubes and an orange ball standing above it.

- Press **Space** (or `Play` in the bottom panel). The cubes and the ball fall and settle on the ground.
- Press `Apply to all`. Every object gets a strong push to the right and scatters.
- Press `Stop`. Everything returns exactly to its starting state.

> **Note:** a simulation never damages your scene. `Stop` always restores the layout you had before `Play`.

## 2. Build Your Own Scene

1. To start from an empty scene, select the objects one by one and press `Delete`.
2. In the `Hierarchy` panel, press `+ Ground` to add a static ground.
3. Press `+ Rectangle`. A cube appears at the center of the view.
4. Use the **Move** tool (`W`) to drag the cube above the ground.
5. Press `Play` and watch it fall.

## 3. Change Its Behavior

After `Stop`, select the cube and open the `Physics` section of the `Inspector`:

- Set `Restitution` to `0.8` and press `Play` again. The cube bounces after landing.
- Set `Friction` to `0.05` and rotate the cube a little (`E`). It now slides on the ground.
- Change `Mass`, then use `Apply to selected`. A heavier object moves less.

## What Next?

- Panels and tools: [Interface Tour](../interface/tour.md)
- What the numbers mean: [Coordinates and Units](../concepts/coordinates-units.md)
