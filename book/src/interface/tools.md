# Transform Tools

Tools decide what clicking and dragging in the Viewport does. The active tool is highlighted in the Toolbar, and the keys `Q`, `W`, `E` and `R` switch between them.

## Select (Q)

Selection only. Click an object to select it (a blue outline appears). Clicking empty space clears the selection. This tool never moves anything, so it is safe for looking around.

## Move (W)

Drag an object to move it. The grab point is where you clicked, not the object's center, so the object does not jump when you start dragging.

The selected object shows two arrows: red for the X axis and green for the Y axis.

## Rotate (E)

Drag to rotate the object around its own center. The object follows the angle of your cursor: moving the mouse around the center turns the object by the same amount. A yellow ring and an angle line appear on the object.

> **Rotation direction:** positive values turn clockwise, because the Y axis points down. See [Coordinates and Units](../concepts/coordinates-units.md).

## Scale (R)

Drag to resize. The scale changes with the ratio of the cursor's distance from the center to its distance when the drag began: moving away enlarges, moving closer shrinks. The minimum scale is 0.01. Two orange square handles appear on the object.

> **Note:** for a circle only the X scale counts, so a circle always stays a circle.

## Rectangle and Circle

Select one of these and **click once** in the Viewport to create a new object right there (a 100 by 100 rectangle, or a circle with radius 50). The tool switches back to `Select` after creating the object.

## Snap

With `Snap` on in the Toolbar:

| Action | Snaps to |
|---|---|
| Moving | multiples of the step (default 10 units) |
| Rotating | multiples of 15 degrees |
| Scaling | multiples of 0.1 |

Snap is great for tidy, precise layouts. Turn it off for subtle movements.

## Related Shortcuts

| Key | Action |
|---|---|
| `Q` / `W` / `E` / `R` | Select / Move / Rotate / Scale |
| `Ctrl+D` | duplicate the selected object |
| `Delete` or `Backspace` | delete |
| `F` | move the camera to the selected object |

Shortcuts do not work while you are typing in a text field.

## Common Mistakes

- **The tools are grayed out:** the simulation is running. Press `Stop`.
- **Clicking an object does not select it:** the object may be hidden (`Visible` is off) or sit underneath another object.
- **I wanted to drag the object but it only got selected:** the active tool is `Select`. Switch to `Move`.

## See Also

- [Interface Tour](tour.md)
- [Scenes and Objects](../concepts/scene-objects.md)
