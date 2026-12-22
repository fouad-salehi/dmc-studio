# Scenes and Assets

One project can hold several scenes, and it can keep track of extra files such as fonts. This chapter covers both.

## What Is It?

A **scene** is one complete setup of objects, animation, camera, effects and lighting. A project can contain many scenes, for example one for each shot of a film, and you work on one of them at a time.

An **asset** is a file that is not part of the project file itself but is used by it, such as a font. The project remembers where each asset is.

## Why Does It Matter?

Separate scenes keep a larger animation organized: one project, one file, many shots. Assets let you use your own fonts and keep them with the project instead of depending on one special file name.

## In DMC Studio

### Scenes

Open the `Project...` window and look under **Scenes**. Every scene in the project is listed.

| Control | What it does |
|---|---|
| Click a name | switches to that scene |
| **Name** box | renames the scene you are working on |
| **Add** | adds an empty scene and switches to it |
| **Duplicate** | copies the current scene, next to it in the list, and switches to the copy |
| **Delete** | deletes the current scene |

A project always has at least one scene, so the last scene cannot be deleted.

Switching saves your work on the current scene into the project in memory, so nothing is lost. The Hierarchy, the Timeline, the camera, the effects and the lighting all belong to the scene, and they change when you switch. The undo history starts again for the new scene, and the playhead goes back to the start.

Scenes can only be switched while the simulation and the export are stopped.

The scene you are working on is the one that gets exported. To export another scene, switch to it first.

### Assets

Open `Project...` and look under **Assets**. For now an asset can be a font: a `.ttf` or `.otf` file.

To add a font, type its path into the `Add` box and press `Add asset`. The file is **copied into the `assets` folder** next to the program, and the project remembers the path `assets/FileName.ttf`. If a different file with the same name is already there, the new one gets a number added to its name. A file that is already in the `assets` folder is not copied again.

Each asset in the list shows:

- its name and its path,
- `(missing)` when the file is not on the disk any more,
- `Use as font` or `Stop using as font`,
- `Remove`, which removes the asset from the project. The file itself stays on the disk.

### Using a Font

Press `Use as font` next to a font asset. All text objects in the project now use it. `Stop using as font` goes back to the default.

When no font is chosen, DMC Studio uses `assets/font.ttf` if that file exists, and otherwise a built-in font with the basic Latin letters. See [Text](../effects/text.md).

The font setting is saved with the project, and loads again when you open it. If the font file is missing, text falls back to the built-in font.

### Moving a Project to Another Computer

Copy the project file from the `projects` folder, **and** the fonts it uses from the `assets` folder. Put them in the same places next to the program on the other computer. Open the project, and check that no asset says `(missing)`.

## Step-by-Step Example

**A second shot in the same project:**

1. Build and save your first shot in a project.
2. In **Scenes** press `Add`. A new empty scene opens.
3. Type `Shot 2` into the **Name** box and build the new shot.
4. Click `Scene 1` in the list to go back. Your first shot is as you left it.
5. Press `Ctrl+S`. Both scenes are saved in the same file.

**A custom font:**

1. Under **Assets**, type the path of a `.ttf` file and press `Add asset`.
2. Press `Use as font` next to it.
3. Add a text object. It is drawn in your font.

## Common Mistakes

- **I deleted a scene by accident:** there is no undo for scenes. If you have not saved, open the project again, or use an Autosave.
- **The font is not used:** the asset says `(missing)`, or `Use as font` was not pressed.
- **The font shows boxes for some letters:** the font does not have those characters. Right-to-left scripts such as Persian are still not supported.
- **Add asset says unsupported file type:** only `.ttf` and `.otf` files are accepted.
- **The Scenes buttons are grayed out:** a simulation or an export is running.

## See Also

- [Projects](projects.md)
- [Text](../effects/text.md)
- [Scenes and Objects](../concepts/scene-objects.md)