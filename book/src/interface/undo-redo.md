# Undo and Redo

Undo and Redo let you step backward and forward through your edits.

## What Is It?

The editor remembers earlier states of the scene. Undo restores the previous state, and Redo brings back the one you just undid.

## Why Does It Matter?

You can experiment freely. A bad drag, an accidental delete or a wrong value is one key press away from being reversed.

## In DMC Studio

- **Undo:** `Ctrl+Z` or the `Undo` button in the Toolbar.
- **Redo:** `Ctrl+Y`, `Ctrl+Shift+Z` or the `Redo` button.

What counts as one step:

- A complete drag with a tool is one step, however long the drag was.
- Creating, duplicating and deleting objects are steps.
- Each change in the Inspector is a step. Typing in a text field makes one step per keystroke.
- Creating, moving and deleting keyframes, changing an easing, and adding or removing tracks and timed impulses are steps.
- Making a new change after an Undo clears the Redo history.

Moving the playhead is not a step. It changes how the scene looks, but it does not change the animation itself.

History keeps the last 100 steps.

## While the Simulation Runs

Undo and Redo are disabled during `Play` and `Pause`, and the simulation records no history. After `Stop` the scene returns to its pre-`Play` state, which is already in the history, so Play and Stop never add steps.

## Step-by-Step Example

1. Drag a cube to a new place with `Move`.
2. Press `Ctrl+Z`. The cube returns to where it was.
3. Press `Ctrl+Y`. The cube goes back to the new place.

## Common Mistakes

- **Undo does nothing:** the simulation is running, or there is nothing left to undo.
- **Redo disappeared:** you made a new change after undoing. A new change replaces the Redo history.

## See Also

- [Transform Tools](tools.md)
- [Play, Pause and Stop](../physics/playback.md)