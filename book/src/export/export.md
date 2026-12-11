# Export

Export turns your scene into pictures or a video that you can share outside DMC Studio.

## What Is It?

The editor draws the scene live, quickly and with a few shortcuts so it stays smooth while you work. Export is the **final quality** drawing. It renders every frame of the animation one by one at the size you choose, with motion blur and smoother edges if you ask for them, and saves the result to a file.

## Why Does It Matter?

The live view is for working. Export is the product: the file you upload, send to a client or put in a presentation.

## In DMC Studio

### Opening the Window

Press `Export...` in the Toolbar. A window with the export settings opens.

### Formats

| Format | What you get | Needs ffmpeg |
|---|---|---|
| **PNG (frame at the playhead)** | one still picture of the moment where the playhead is | no |
| **PNG sequence** | one numbered picture for every frame, in a folder | no |
| **GIF** | a looping animated picture | no |
| **MP4 (H.264)** | a video that plays almost everywhere | yes |
| **WebM (VP9)** | a video for the web, with optional transparency | yes |

### Settings

| Setting | Meaning |
|---|---|
| **Size** | the width and height of the picture. The shape is always 16:9, the same as the camera frame |
| **FPS** | frames per second of the output. GIF is limited to 50 |
| **Start** and **Duration** | which part of the animation to export, in seconds |
| **Use timeline length** | copies FPS and Duration from the timeline and sets Start to 0 |
| **Quality** | from 0 to 100. Higher is sharper and the file is bigger. For GIF it makes the color conversion better and slower |
| **Background** | the color behind everything |
| **Transparent background** | leaves the background see-through. Works with PNG, PNG sequence, GIF and WebM |
| **Samples** and **Shutter** | motion blur. See [Motion Blur](../effects/motion-blur.md) |
| **Antialiasing** | smoother edges. The picture is drawn at double size and shrunk. It is skipped for the very large sizes |
| **Name** | the name of the file or the folder. Letters, digits, `_` and `-` only |

The window also shows the final size, the number of frames and the path of the result.

### What You Get

The exported picture is what you see in `Camera Preview`: the scene through the scene camera, with particles, text, shadows, glow, fade and flash. The only difference is that there are no black bars, because the picture fills the whole frame.

### Where Files Go

Everything goes into a folder named `exports` next to where the program runs, which is the project folder when you use `cargo run`.

- A video, GIF or single PNG is a file: `exports/Name.mp4`.
- A PNG sequence is a folder: `exports/Name/frame_00001.png`, `frame_00002.png` and so on.

An existing file or folder with the same name is overwritten.

### Running an Export

Press `Export`. A progress bar shows how many frames are done. You can keep watching the window and press `Cancel` to stop. While an export runs, the editor is locked, as during a simulation. When it finishes the window shows the full path of the result.

### Installing ffmpeg

MP4 and WebM are encoded by a separate free program called **ffmpeg**. Download it from ffmpeg.org, put it somewhere permanent and add its `bin` folder to your `PATH`. Then open a new terminal and check that `ffmpeg -version` works. If it is missing, the export of those two formats stops with a clear message, and PNG and GIF still work.

### Transparency

With `Transparent background` ticked, the background is see-through. Semi-transparent soft edges, such as glow and shadows, are mixed with the empty background, so they look best when the picture is placed over a dark image. GIF has only on-or-off transparency, so soft edges become hard. MP4 cannot be transparent.

### How the Frames Are Made

Before the first frame, DMC Studio plays the whole simulation once, in the background, with the same fixed steps as `Play`, and records where everything is at every step. Then each frame is built from that record. This keeps exports exactly the same every time and allows motion blur at any moment.

## Step-by-Step Example

**A short MP4:**

1. Build and check your scene with `Camera Preview` and `Play`.
2. Press `Export...`. Choose `MP4 (H.264)` and the size `1920 x 1080`.
3. Press `Use timeline length`. Set `Name` to `my-shot`.
4. Set `Samples` to `6` and leave `Shutter` at `0.5`.
5. Press `Export` and wait for the progress bar to finish.
6. Open `exports/my-shot.mp4`.

**A still picture of one moment:**

1. Drag the playhead to the moment you want.
2. Choose `PNG (frame at the playhead)` and press `Export`.

## Common Mistakes

- **ffmpeg was not found:** install it and add it to your `PATH`, or export PNG or GIF instead. Open a new terminal after changing the `PATH`.
- **The video looks different from the preview:** the preview is sharp and fast. Check the `Samples`, `Shutter` and `Antialiasing` settings.
- **The export is very slow:** large sizes, many samples and antialiasing multiply the work. Test with `640 x 360` and few samples first.
- **I cannot tick Transparent background:** the format does not support it. Choose PNG, PNG sequence, GIF or WebM.
- **ffmpeg failed:** the output file may be open in another program. Close it and export again.
- **The text shows boxes:** the built-in font has only basic Latin letters. See [Text](../effects/text.md).
- **The GIF file is huge:** reduce the size and the FPS. A 640 pixel wide GIF at 15 FPS is a good start.
- **The editor is locked:** an export is running. Wait or press `Cancel`.

## See Also

- [Motion Blur](../effects/motion-blur.md)
- [Camera](../effects/camera.md)
- [Play, Pause and Stop](../physics/playback.md)