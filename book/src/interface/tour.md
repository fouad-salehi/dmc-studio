# Interface Tour

The main screen has five areas. Each has a specific job.

## Toolbar (Top)

- **Tools:** `Select`, `Move`, `Rotate`, `Scale`, `Rectangle` and `Circle`. See [Transform Tools](tools.md).
- **Snap:** when on, movement, rotation and scale stick to round steps. The number next to it is the movement step.
- **Debug:** three checkboxes, `Shapes`, `Velocity` and `Contacts`, that draw physics information over the scene.
- **Undo and Redo:** step backward and forward through your edits.

## Hierarchy (Left)

The list of every object in the scene. Click a name to select that object.

- `+ Rectangle` and `+ Circle`: add a new object at the center of the view.
- `+ Ground`: add a wide static ground below the view.
- `Duplicate`: copy the selected object, slightly below and to the right of the original. The copy's name ends with `_copy`.
- `Delete`: remove the selected object.

> **Note:** the list is flat for now. Grouping and parent-child relationships do not exist yet.

## Viewport (Center)

The main workspace, where you see the scene and work on it.

- **Zoom:** mouse wheel. Zoom is centered on the cursor, not on the middle of the screen.
- **Pan:** hold the right or middle mouse button and drag.
- **Select:** left click an object. When objects overlap, the topmost one (the last in the list) is selected. Hidden objects cannot be selected.
- **Grid:** faint lines every 100 units. The zero axes are brighter.

## Inspector (Right)

Shows the properties of the selected object and lets you edit them:

- Name and visibility
- **Transform:** position, rotation and scale
- **Shape:** rectangle size or circle radius
- **Physics:** body type, mass, friction and more
- Color

When nothing is selected, the Inspector shows the **scene gravity** instead.

## Timeline (Bottom)

For now it controls the simulation:

- `Play` and `Pause`: start or temporarily stop.
- `Stop`: end the simulation and return to the state before `Play`.
- `Step`: advance by exactly one small step (one sixtieth of a second).
- Elapsed time since the simulation started.
- **Impulse:** push the selected object or every object (only while the simulation is running).

Tracks and keyframes will be added to this panel later.

## While the Simulation Runs

During `Play` or `Pause`, scene editing is locked: the tools, the Hierarchy buttons, the Inspector and Undo are disabled. Changing things by hand in the middle of a simulation would mix with the physics result. Selecting objects in the Hierarchy still works, so you can watch their live values and choose the target of an impulse. Press `Stop` to edit again.

## See Also

- [Transform Tools](tools.md)
- [Scenes and Objects](../concepts/scene-objects.md)
