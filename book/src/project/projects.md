# Projects

A project is your work saved in a file. You can close the program, come back next week and open exactly what you left.

## What Is It?

A **project** holds everything that makes up your animation: the scenes with all their objects, the animation tracks, the camera, the effects and lighting, the export settings and the list of extra files such as fonts. It is saved as one file with the extension `.dmc`.

An easy comparison: a project is a document in a word processor. You create a new one, work on it, save it, and open it again later.

## Why Does It Matter?

Without saving, everything you build disappears when the window closes. A project also lets you keep many animations side by side and move your work to another computer.

## In DMC Studio

### The Project Window

Press `Project...` in the Toolbar. The name of the project is shown next to the button, with a `*` after it when there are changes that are not saved yet.

| Control | What it does |
|---|---|
| **Name** | the display name of the project |
| **New** | starts an empty project |
| **Open...** | shows the projects in the `projects` folder and a box for typing any path |
| **Save** | saves the project to its file. `Ctrl+S` does the same |
| **Save As** | saves under the name typed in the `Save as` box |
| **Autosave** | saves a backup copy automatically. See below |

The window also shows the path of the project file, and whether the changes are saved. A message line at the bottom reports what happened, such as `Saved projects/Shot_1.dmc` or an error.

### Saving

A new project has no file yet. Press `Save`, type a name in `Save as` and press `Save As`. The file goes into a folder named `projects` next to the program, with the name made safe for files: letters, digits, `_` and `-` are kept and spaces become `_`.

Saving is safe. The program writes a temporary file first and only then replaces the real one, so a power cut in the middle never leaves you with a broken project.

You can only save while the simulation and the export are stopped. During `Play` the scene is in a simulated state, and saving it would store the wrong picture.

### Opening

`Open...` lists the files in the `projects` folder. Press `Open` next to one to load it. To open a file somewhere else, type its path into the `Path` box.

Opening replaces what you are working on. The undo history starts again, because it belongs to the old project.

### Unsaved Changes

If you press `New` or `Open`, or close the window, while there are unsaved changes, a small window asks what to do:

- **Save:** saves first, then continues. A project that has no file yet cannot be saved this way. The Project window opens so you can give it a name, and nothing is thrown away.
- **Discard changes** or **Quit without saving:** continues and loses the changes.
- **Cancel:** goes back to your work.

### Autosave

With `Autosave` ticked, DMC Studio saves a backup copy every number of seconds you choose (10 to 600, default 60), but only when there are unsaved changes and nothing is running.

Backups go to `projects/autosave/` and never replace your real file. A normal save deletes the backup of that project.

If the program closes unexpectedly, open `Open...` and look under **Autosaves**. Press `Recover` to load the backup. It opens as an unsaved project, so give it a name and save it to keep it.

### What Is Saved

- all scenes, with their objects, transforms, shapes, colors and physics settings
- particle emitters and text objects with all their settings
- every track, keyframe, easing and timed impulse
- the camera, the effects and the lighting
- the export settings
- the position of the editing view and of the playhead
- the list of assets and the chosen font

The undo history and the state of a running simulation are not saved.

### The File Format

A `.dmc` file is plain text in the JSON format, so it can be read, compared and kept in version control. At the top it says what it is (`format`), which version of the format it uses (`version`) and which program version saved it (`saved_with`).

The version number lets the program deal with old files. When the format changes in a future release, DMC Studio upgrades older files as it opens them. A file made by a **newer** program than yours is refused with a clear message instead of being half-read.

### Automatic Repair

When a project opens, the program checks it and quietly fixes what it can: tracks and timed impulses that point to an object that no longer exists are removed, two objects with the same internal number get different numbers, a camera that follows a missing object stops following, a font that is not in the asset list is forgotten, and values outside their allowed range are clamped. A damaged file does not stop the program from opening.

## Step-by-Step Example

1. Build a small scene, for example a ground and a falling cube.
2. Press `Project...`. Type `first-shot` in the `Save as` box and press `Save As`.
3. The window shows `File: projects/first-shot.dmc`. Move the cube. The name in the Toolbar gets a `*`.
4. Press `Ctrl+S`. The `*` disappears.
5. Press `New`, build something else, then press `Open...` and open `first-shot` again to see your first scene.

## Common Mistakes

- **Save does nothing:** a simulation or an export is running. Press `Stop` or wait for it to finish.
- **Save asks for a name:** the project has no file yet. Use `Save As`.
- **Open says the file is not a DMC Studio project:** the file is not a `.dmc` project, or it is empty.
- **Open says the project is from a newer version:** update DMC Studio to open it.
- **My changes are not in the file after a crash:** only changes saved by you or by Autosave are kept. Use `Recover` for the last backup.
- **A project looks smaller than I remember:** the repair step removed broken parts. The message line does not list them, so keep backups of important projects.

## See Also

- [Scenes and Assets](scenes-assets.md)
- [Export](../export/export.md)
- [Keyboard Shortcuts](../reference/shortcuts.md)