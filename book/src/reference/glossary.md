# Glossary

**Accumulator**
A value that collects real elapsed time and releases it in fixed physics steps. See [The Fixed Timestep](../physics/fixed-timestep.md).

**Anim**
The setting of a Position or Rotation track that lets keyframes control the property while the simulation runs. See [Combining Physics and Keyframes](../animation/physics-and-keyframes.md).

**Angular velocity**
How fast an object rotates, in degrees per second.

**Antialiasing**
Smoothing the jagged edges of shapes. In an export, the picture is drawn at double size and shrunk. See [Export](../export/export.md).

**Asset**
A file used by a project but kept outside the project file, such as a font. See [Scenes and Assets](../project/scenes-assets.md).

**Autosave**
A backup copy of the project that is saved automatically while there are unsaved changes. See [Projects](../project/projects.md).

**Body type**
Static, Dynamic or Kinematic. Decides how an object takes part in physics. See [Body Types](../physics/body-types.md).

**Burst**
An emitter mode that releases a fixed number of particles all at once.

**Camera**
The scene's viewpoint. It has position, zoom, rotation, shake and an optional follow target. See [Camera](../effects/camera.md).

**Camera Preview**
A Toolbar option that shows the scene through the scene camera, with the fade and flash effects, instead of the editing view.

**Casts Shadow**
An object setting that decides whether the object throws a shadow.

**Collider**
The shape the physics engine uses to detect collisions. In DMC Studio it matches the visible shape and its final size.

**Contact point**
A point where two objects touch.

**Damping**
A drag that slowly reduces speed (linear) or rotation (angular).

**Duration**
The length of the editable timeline, in seconds. For a particle stream, a text reveal or an export, how long it takes.

**Dynamic body**
A body fully controlled by physics.

**Easing**
A curve that decides how a value travels between two keyframes. See [Easing](../animation/easing.md).

**Effects**
The Hierarchy entry that holds the Fade and Flash settings. See [Fade and Flash](../effects/fade-flash.md).

**Emitter**
An object that releases particles. See [Particles](../effects/particles.md).

**Export**
Rendering the animation to pictures or a video at final quality. See [Export](../export/export.md).

**Fade**
A color laid over the whole camera frame. At 0 the scene is fully visible, at 1 only the color shows.

**Fade Letters**
A text reveal in which each letter fades in, one after the other.

**ffmpeg**
A free program that DMC Studio uses to encode MP4 and WebM videos.

**Flash**
A color laid over the camera frame for a short burst, usually white. It works like a fade but is drawn under it.

**Follow**
A camera setting that makes the camera track an object. The camera's position then becomes an offset from that object.

**Force**
A push that lasts for a duration. Not available yet.

**FPS**
Frames per second of the timeline or of an export. It sets how finely time is divided.

**Frame**
One step of the timeline. Keyframes always sit on whole frames. The camera frame is the 1280 by 720 rectangle the camera sees.

**Friction**
Resistance to sliding between two surfaces.

**Gizmo**
The handles drawn on the selected object by the active tool.

**Glow**
A soft halo of an object's, a text's or a particle's own color around it. See [Glow and Shadows](../effects/glow-shadows.md).

**Glow Boost**
A scene-wide multiplier for every glow, set in the Lighting entry.

**Image sequence**
A folder of numbered pictures, one for each frame of an animation.

**Impulse**
An instantaneous change of speed. See [Force and Impulse](../physics/impulse.md).

**Interpolation**
Calculating the values between two keyframes.

**Keyframe**
A value a property should have at a specific moment. See [Timeline and Keyframes](../animation/timeline-keyframes.md).

**Kinematic body**
A body that moves at a set velocity and ignores gravity and collisions.

**Letterbox**
The black bars shown around the camera frame in Camera Preview when the window shape does not match 16:9.

**Lighting**
The Hierarchy entry that holds the shadow settings and the glow boost. See [Glow and Shadows](../effects/glow-shadows.md).

**Motion blur**
A smear along the path of moving things, made by averaging several moments inside the shutter time. Applied during export. See [Motion Blur](../effects/motion-blur.md).

**Object**
Anything placed in a scene.

**Particle**
A tiny short-lived shape released by an emitter.

**Phys**
The setting of a Position or Rotation track that leaves the property to physics while the simulation runs.

**Playhead**
The orange line on the timeline that marks the moment you are looking at.

**Preset**
A ready-made set of emitter settings, such as Dust or Explosion.

**Project**
Your work saved in a `.dmc` file: scenes, animation, export settings and the list of assets. See [Projects](../project/projects.md).

**Restitution**
How much speed returns after an impact, which means how bouncy a contact is.

**Reveal**
The way a text object appears over time: None, Typewriter, Fade or Fade Letters. See [Text](../effects/text.md).

**Samples**
How many moments are drawn and averaged for each exported frame to make motion blur.

**Scene**
One complete setup of objects, animation, camera, effects and lighting. A project can hold several scenes. See [Scenes and Assets](../project/scenes-assets.md).

**Screen space**
Coordinates measured in window pixels. Changes with pan and zoom.

**Seed**
A number that decides the randomness of an emitter. The same seed always gives the same particles.

**Shadow**
A soft dark copy of an object, shifted away from the light and drawn behind it.

**Shake**
A small, repeating camera movement used to sell impacts. Its strength is keyframed through the Shake Amount.

**Shutter**
How long the imaginary camera shutter stays open for each frame, as a fraction of the frame time. It sets the strength of motion blur.

**Snapshot**
A saved copy of the scene taken at `Play` and restored at `Stop`.

**Static body**
A body that never moves, unless its Position or Rotation is animated.

**Stream**
An emitter mode that releases particles continuously at a steady rate.

**Text object**
An object that draws words and can reveal them over time. See [Text](../effects/text.md).

**Timeline**
The panel and data that hold tracks, keyframes and timed impulses.

**Track**
A row of keyframes for one property of one object, of the camera, of the effects or of the lighting.

**Transform**
An object's position, rotation and scale.

**Typewriter**
A text reveal in which the letters appear one after another.

**Version**
The number inside a project file that tells the program which format the file uses, so that older files can be upgraded and newer ones refused. See [Projects](../project/projects.md).

**Viewport**
The central area where the scene is displayed and edited.

**World space**
Coordinates of the scene itself, independent of the camera.