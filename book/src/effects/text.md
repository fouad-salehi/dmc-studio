# Text

Text objects put words into the scene. They can appear all at once, type themselves out letter by letter or fade in, and they follow the same rules as every other object.

## What Is It?

A **text object** is an ordinary object that draws a line of text instead of a shape. You can move, rotate, scale, duplicate and key it like a cube. On top of that it has a **reveal**: a way for the words to appear over time.

An easy comparison: a title card in a film. The words are placed on screen, and then they fade in or are typed out at the right moment.

## Why Does It Matter?

The last beat of a cinematic scene is often a title or a line of text. A reveal that is timed with the action, such as the words fading in just after the dust settles, makes the shot feel finished.

## In DMC Studio

### Creating Text

Press `+ Text` in the `Hierarchy` panel. A text object with the word `Hello` appears at the center of the view. Select it and open the `Inspector`.

### Text Settings

| Setting | Meaning |
|---|---|
| **Text** box | the words to show. Up to 200 characters |
| **Size** | the height of the text in pixels. From 4 to 400 |
| **Reveal** | how the text appears: `None`, `Typewriter`, `Fade` or `Fade Letters` |
| **Start** | when the reveal begins, in seconds (shown when Reveal is not `None`) |
| **Duration** | how long the reveal takes, in seconds |

The usual object settings also apply: **Position**, **Rotation**, **Scale**, **Opacity**, **Color** and **Glow**. The text takes the object's color and opacity. Scaling the object scales the text: the final size is `Size` times the X scale.

### Reveal Styles

| Style | What happens |
|---|---|
| **None** | the text is always fully visible. This is the default |
| **Typewriter** | the letters appear one after another, at an even pace |
| **Fade** | the whole text fades in together |
| **Fade Letters** | each letter fades in, one after the other, in a smooth wave |

A reveal depends only on time, so dragging the playhead shows it forward and backward, and the same scene always looks the same. Before `Start` the revealed styles show nothing, and after `Start + Duration` all of the text is visible. A `Duration` of `0` shows everything at once at `Start`.

The button `At playhead` next to `Start` copies the position of the orange playhead, just like for particle emitters.

### Fading Out

The reveal only covers the way in. To fade the text out, key its **Opacity**: `1` before the moment and `0` after it.

### Glow

Give the text a `Glow` to surround it with a soft halo of its own color. The scene's `Glow Boost` in the `Lighting` entry multiplies it. Text does not cast a shadow. See [Glow and Shadows](glow-shadows.md).

### Physics

A text object takes no part in physics. It never falls, it does not collide with anything, and it does not push other objects, even if its body type is `Dynamic`. It still moves along keyframes.

### The Selection Box

The box drawn around a selected text is an estimate of the text's size. It is meant for selecting and moving the text and may not match the letters exactly.

### Fonts

By default DMC Studio draws text with a built-in font that has the basic Latin letters, digits and common punctuation. To use another font, put a TrueType file named `font.ttf` in the `assets` folder next to the program, and restart. The program loads it automatically if it exists.

Right-to-left scripts such as Persian and Arabic are not supported. The letters are drawn one by one from left to right and are not joined, so those scripts do not look correct.

## Step-by-Step Example

**A title that types itself out after an explosion at second 3:**

1. Press `+ Text`. Type `THE END` in the text box and set `Size` to `96`.
2. Set `Reveal` to `Typewriter`. Move the playhead to second 3.5 and press `At playhead` next to `Start`. Set `Duration` to `1.2`.
3. Drag the playhead across second 3.5 to second 5 and watch the letters appear.
4. Select the text and set its `Glow` to `0.8` for a soft halo.
5. Key `Opacity` as `1` at second 4.8 and as `0` at second 5, so the text fades out at the end.
6. Tick `Camera Preview` and press `Play`.

## Common Mistakes

- **I do not see the text:** `Reveal` is not `None` and the playhead is before `Start`. Move the playhead past the start of the reveal.
- **The letters are boxes or missing:** the built-in font has no glyph for that character. Use plain Latin letters, or add a `font.ttf` that has them.
- **The text is too small or too large:** change `Size`, or use the Scale tool.
- **The selection box is a little off:** it is an estimate of the size.
- **The text does not fade out:** the reveal only fades in. Key the `Opacity` for the way out.
- **The text still shows when I expect it hidden:** `Reveal` is `None`. Pick a reveal style.

## See Also

- [Glow and Shadows](glow-shadows.md)
- [Particles](particles.md)
- [Timeline and Keyframes](../animation/timeline-keyframes.md)