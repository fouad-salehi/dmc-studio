use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};

use super::settings::{ExportFormat, ExportSettings};

pub fn ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

pub fn ffmpeg_args(settings: &ExportSettings, width: u32, height: u32, output: &str) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    let mut push = |items: &[&str]| {
        for item in items {
            args.push((*item).to_owned());
        }
    };

    push(&["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s"]);
    args.push(format!("{width}x{height}"));
    args.push("-r".to_owned());
    args.push(settings.fps.to_string());
    args.push("-i".to_owned());
    args.push("-".to_owned());
    args.push("-an".to_owned());

    let crf = settings.crf().to_string();
    match settings.format {
        ExportFormat::Mp4 => {
            args.extend(
                ["-c:v", "libx264", "-preset", "medium", "-crf"]
                    .iter()
                    .map(|s| (*s).to_owned()),
            );
            args.push(crf);
            args.extend(
                ["-pix_fmt", "yuv420p", "-movflags", "+faststart"]
                    .iter()
                    .map(|s| (*s).to_owned()),
            );
        }
        ExportFormat::WebM => {
            args.extend(["-c:v", "libvpx-vp9", "-crf"].iter().map(|s| (*s).to_owned()));
            args.push(crf);
            args.extend(["-b:v", "0"].iter().map(|s| (*s).to_owned()));
            if settings.transparent {
                args.extend(
                    ["-pix_fmt", "yuva420p", "-auto-alt-ref", "0"]
                        .iter()
                        .map(|s| (*s).to_owned()),
                );
            } else {
                args.extend(["-pix_fmt", "yuv420p"].iter().map(|s| (*s).to_owned()));
            }
        }
        _ => {}
    }

    args.push(output.to_owned());
    args
}

pub enum Sink {
    Png {
        path: PathBuf,
    },
    PngSequence {
        dir: PathBuf,
    },
    Gif {
        encoder: gif::Encoder<BufWriter<File>>,
        delay: u16,
        speed: i32,
        path: PathBuf,
    },
    Ffmpeg {
        child: Child,
        stdin: Option<ChildStdin>,
        path: PathBuf,
    },
}

fn ensure_parent(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create folder {}: {e}", parent.display()))?;
    }
    Ok(())
}

fn write_png(path: &Path, rgba: &[u8], width: u32, height: u32) -> Result<(), String> {
    let file = File::create(path).map_err(|e| format!("Cannot create {}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())
}

fn saved_message(path: &Path) -> String {
    let full = std::env::current_dir()
        .map(|dir| dir.join(path))
        .unwrap_or_else(|_| path.to_path_buf());
    format!("Saved {}", full.display())
}

impl Sink {
    pub fn open(settings: &ExportSettings, width: u32, height: u32) -> Result<Sink, String> {
        let path = settings.output_path();
        match settings.format {
            ExportFormat::Png => {
                ensure_parent(&path)?;
                Ok(Sink::Png { path })
            }
            ExportFormat::PngSequence => {
                fs::create_dir_all(&path)
                    .map_err(|e| format!("Cannot create folder {}: {e}", path.display()))?;
                Ok(Sink::PngSequence { dir: path })
            }
            ExportFormat::Gif => {
                ensure_parent(&path)?;
                let file = File::create(&path)
                    .map_err(|e| format!("Cannot create {}: {e}", path.display()))?;
                let mut encoder =
                    gif::Encoder::new(BufWriter::new(file), width as u16, height as u16, &[])
                        .map_err(|e| e.to_string())?;
                encoder
                    .set_repeat(gif::Repeat::Infinite)
                    .map_err(|e| e.to_string())?;
                let delay = ((100.0 / settings.fps.max(1) as f32).round() as u16).max(2);
                Ok(Sink::Gif {
                    encoder,
                    delay,
                    speed: settings.gif_speed(),
                    path,
                })
            }
            ExportFormat::Mp4 | ExportFormat::WebM => {
                ensure_parent(&path)?;
                let args = ffmpeg_args(settings, width, height, &path.to_string_lossy());
                let mut child = Command::new("ffmpeg")
                    .args(&args)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|e| format!("Cannot start ffmpeg: {e}"))?;
                let stdin = child.stdin.take();
                Ok(Sink::Ffmpeg { child, stdin, path })
            }
        }
    }

    pub fn write(&mut self, rgba: &[u8], width: u32, height: u32, index: u32) -> Result<(), String> {
        match self {
            Sink::Png { path } => write_png(path, rgba, width, height),
            Sink::PngSequence { dir } => {
                let path = dir.join(format!("frame_{:05}.png", index + 1));
                write_png(&path, rgba, width, height)
            }
            Sink::Gif {
                encoder,
                delay,
                speed,
                ..
            } => {
                let mut pixels = rgba.to_vec();
                let mut frame =
                    gif::Frame::from_rgba_speed(width as u16, height as u16, &mut pixels, *speed);
                frame.delay = *delay;
                encoder.write_frame(&frame).map_err(|e| e.to_string())
            }
            Sink::Ffmpeg { stdin, .. } => match stdin.as_mut() {
                Some(pipe) => pipe
                    .write_all(rgba)
                    .map_err(|e| format!("ffmpeg stopped unexpectedly: {e}")),
                None => Err("ffmpeg input is closed".to_owned()),
            },
        }
    }

    pub fn finish(self) -> Result<String, String> {
        match self {
            Sink::Png { path } => Ok(saved_message(&path)),
            Sink::PngSequence { dir } => Ok(saved_message(&dir)),
            Sink::Gif { encoder, path, .. } => {
                drop(encoder);
                Ok(saved_message(&path))
            }
            Sink::Ffmpeg {
                mut child,
                stdin,
                path,
            } => {
                drop(stdin);
                let status = child
                    .wait()
                    .map_err(|e| format!("ffmpeg did not finish: {e}"))?;
                if status.success() {
                    Ok(saved_message(&path))
                } else {
                    Err(format!(
                        "ffmpeg failed ({status}). Check that the output file is not open in another program."
                    ))
                }
            }
        }
    }

    pub fn abort(self) {
        if let Sink::Ffmpeg {
            mut child, stdin, ..
        } = self
        {
            drop(stdin);
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_pair(args: &[String], first: &str, second: &str) -> bool {
        args.windows(2).any(|w| w[0] == first && w[1] == second)
    }

    #[test]
    fn mp4_arguments_use_h264_and_yuv420p() {
        let mut settings = ExportSettings::default();
        settings.format = ExportFormat::Mp4;
        settings.fps = 24;
        let args = ffmpeg_args(&settings, 1280, 720, "out.mp4");
        assert!(has_pair(&args, "-s", "1280x720"));
        assert!(has_pair(&args, "-r", "24"));
        assert!(has_pair(&args, "-c:v", "libx264"));
        assert!(has_pair(&args, "-pix_fmt", "yuv420p"));
        assert!(has_pair(&args, "-crf", &settings.crf().to_string()));
        assert_eq!(args.last().map(String::as_str), Some("out.mp4"));
    }

    #[test]
    fn input_is_read_from_stdin_as_raw_rgba() {
        let settings = ExportSettings::default();
        let args = ffmpeg_args(&settings, 640, 360, "out.mp4");
        assert!(has_pair(&args, "-f", "rawvideo"));
        assert!(has_pair(&args, "-pix_fmt", "rgba"));
        assert!(has_pair(&args, "-i", "-"));
    }

    #[test]
    fn webm_uses_vp9_with_optional_alpha() {
        let mut settings = ExportSettings::default();
        settings.format = ExportFormat::WebM;
        settings.transparent = false;
        let opaque = ffmpeg_args(&settings, 640, 360, "out.webm");
        assert!(has_pair(&opaque, "-c:v", "libvpx-vp9"));
        assert!(has_pair(&opaque, "-pix_fmt", "yuv420p"));

        settings.transparent = true;
        let alpha = ffmpeg_args(&settings, 640, 360, "out.webm");
        assert!(has_pair(&alpha, "-pix_fmt", "yuva420p"));
        assert!(has_pair(&alpha, "-auto-alt-ref", "0"));
    }
}