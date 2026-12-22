# Interface Tour

The main screen has five areas. Each has a specific job.

## Toolbar (Top)

- **Project...:** opens the project window. The name of the project is shown next to it, with a `*` when there are unsaved changes. See [Projects](../project/projects.md).
- **Tools:** `Select`, `Move`, `Rotate`, `Scale`, `Rectangle` and `Circle`. See [Transform Tools](tools.md).
- **Snap:** when on, movement, rotation and scale stick to round steps. The number next to it is the movement step.
- **Debug:** three checkboxes, `Shapes`, `Velocity` and `Contacts`, that draw physics information over the scene.
- **Camera Preview:** shows the scene through the scene camera, with the fade and flash effects. See [Camera](../effects/camera.md).
- **Export...:** opens the export window. See [Export](../export/export.md).
- **Undo and Redo:** step backward and forward through your edits.

## Hierarchy (Left)

The list of every object in the scene. Click a name to select that object. Three fixed entries sit at the top: `Camera` selects the scene camera, `Effects` selects the fade and flash settings, and `Lighting` selects the shadows and the glow boost.

- `+ Rectangle` and `+ Circle`: add a new object at the center of the view.
- `+ Ground`: add a wide static ground below the view.
- `+ Text`: add a text object. See [Text](../effects/text.md).
- `+ Emitter`: open a menu of particle presets and add an emitter. See [Particles](../effects/particles.md).
- `Duplicate`: copy the selected object, slightly below and to the right of the original. The copy's name ends with `_copy`.
- `Delete`: remove the selected object.

The order of the list is the drawing order: lower items are drawn over higher ones.

> **Note:** the list is flat for now. Grouping and parent-child relationships do not exist yet.

## Viewport (Center)

The main workspace, where you see the scene and work on it.

- **Zoom:** mouse wheel. Zoom is centered on the cursor, not on the middle of the screen.
- **Pan:** hold the right or middle mouse button and drag.
- **Select:** left click an object. When objects overlap, the topmost one (the last in the list) is selected. Hidden objects cannot be selected.
- **Grid:** faint lines every 100 units. The zero axes are brighter.
- **Camera frame:** the blue rectangle shows what the scene camera sees.
- **Emitter marker:** an orange circle shows where a particle emitter sits. It appears only in the editing view.
- **Shadows, glow and text** appear on the scene as they will in the final picture.

## Inspector (Right)

Shows the properties of the selected object and lets you edit them:

- Name and visibility
- **Transform:** position, rotation and scale
- **Shape:** rectangle size or circle radius (not shown for text)
- **Physics:** body type, mass, friction and more
- Opacity and color, `Glow` and `Casts Shadow`
- **Particle Emitter:** the settings of a particle emitter, shown only for emitters
- **Text:** the words, size and reveal, shown only for text objects

Next to Position, Rotation, Scale and Opacity there is a `Key` button. It stores the current value as a keyframe at the playhead. See [Timeline and Keyframes](../animation/timeline-keyframes.md).

When the `Camera`, `Effects` or `Lighting` entry is selected, the Inspector shows its settings. When nothing is selected, it shows the **scene gravity**. The Inspector scrolls when its content is longer than the window.

## Timeline (Bottom)

The home of playback and animation:

- `Play` and `Pause`: start or temporarily stop.
- `Stop`: end the simulation and return to the state before `Play`.
- `Step`: advance by exactly one small step (one sixtieth of a second).
- Frame buttons, the frame counter, FPS, Duration and Zoom.
- The `+ Track` menu for adding tracks to the selected object, the camera, the effects or the lighting.
- **Impulse:** push the selected object or every object during a simulation, or place timed impulses on the timeline.
- The ruler with the playhead, one row for each track and an `Impulses` lane.

## While the Simulation or an Export Runs

During `Play` or `Pause`, and while an export is running, scene editing is locked: the tools, the Hierarchy buttons, the Inspector, keyframe editing, Undo, saving and switching scenes are disabled. Changing things by hand in the middle of a simulation would mix with the physics result. Selecting objects in the Hierarchy still works, so you can watch their live values and choose the target of an impulse. Press `Stop`, or wait for the export to finish, to edit again.

## See Also

- [Transform Tools](tools.md)
- [Scenes and Objects](../concepts/scene-objects.md)
- [Timeline and Keyframes](../animation/timeline-keyframes.md)
- [Camera](../effects/camera.md)
- [Particles](../effects/particles.md)
- [Text](../effects/text.md)
- [Fade and Flash](../effects/fade-flash.md)
- [Glow and Shadows](../effects/glow-shadows.md)
- [Export](../export/export.md)
- [Projects](../project/projects.md)