use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const WIDTH_PRESETS: [u32; 6] = [640, 854, 1280, 1920, 2560, 3840];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportFormat {
    Png,
    PngSequence,
    Gif,
    Mp4,
    WebM,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 5] = [
        ExportFormat::Png,
        ExportFormat::PngSequence,
        ExportFormat::Gif,
        ExportFormat::Mp4,
        ExportFormat::WebM,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ExportFormat::Png => "PNG (frame at the playhead)",
            ExportFormat::PngSequence => "PNG sequence",
            ExportFormat::Gif => "GIF",
            ExportFormat::Mp4 => "MP4 (H.264)",
            ExportFormat::WebM => "WebM (VP9)",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Png | ExportFormat::PngSequence => "png",
            ExportFormat::Gif => "gif",
            ExportFormat::Mp4 => "mp4",
            ExportFormat::WebM => "webm",
        }
    }

    pub fn uses_ffmpeg(self) -> bool {
        matches!(self, ExportFormat::Mp4 | ExportFormat::WebM)
    }

    pub fn supports_transparency(self) -> bool {
        matches!(
            self,
            ExportFormat::Png | ExportFormat::PngSequence | ExportFormat::Gif | ExportFormat::WebM
        )
    }

    pub fn is_single_frame(self) -> bool {
        self == ExportFormat::Png
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportSettings {
    pub format: ExportFormat,
    pub width: u32,
    pub fps: u32,
    pub start: f32,
    pub duration: f32,
    pub quality: u32,
    pub background: [f32; 3],
    pub transparent: bool,
    pub motion_blur: u32,
    pub shutter: f32,
    pub antialias: bool,
    pub name: String,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            format: ExportFormat::Mp4,
            width: 1280,
            fps: 30,
            start: 0.0,
            duration: 5.0,
            quality: 80,
            background: [0.0, 0.0, 0.0],
            transparent: false,
            motion_blur: 1,
            shutter: 0.5,
            antialias: true,
            name: "export".to_owned(),
        }
    }
}

fn even(value: u32) -> u32 {
    ((value / 2) * 2).max(2)
}

impl ExportSettings {
    pub fn height_for(width: u32) -> u32 {
        even((width as f32 * 9.0 / 16.0).round() as u32)
    }

    pub fn height(&self) -> u32 {
        Self::height_for(self.width)
    }

    pub fn frames(&self) -> u32 {
        if self.format.is_single_frame() {
            1
        } else {
            (self.duration * self.fps as f32).ceil().max(1.0) as u32
        }
    }

    pub fn frame_time(&self, index: u32) -> f32 {
        if self.format.is_single_frame() {
            self.start
        } else {
            self.start + index as f32 / self.fps.max(1) as f32
        }
    }

    pub fn effective_samples(&self) -> u32 {
        if self.shutter <= 0.0 {
            1
        } else {
            self.motion_blur.clamp(1, 16)
        }
    }

    pub fn sample_time(&self, frame_time: f32, sample: u32) -> f32 {
        let samples = self.effective_samples();
        if samples <= 1 {
            return frame_time;
        }
        let spread = self.shutter / self.fps.max(1) as f32;
        let position = (sample as f32 + 0.5) / samples as f32 - 0.5;
        (frame_time + position * spread).max(0.0)
    }

    pub fn supersample(&self) -> u32 {
        if self.antialias && self.width <= 2560 {
            2
        } else {
            1
        }
    }

    pub fn crf(&self) -> u32 {
        let quality = self.quality.min(100) as f32;
        match self.format {
            ExportFormat::WebM => (40.0 - quality * 0.2).round() as u32,
            _ => (35.0 - quality * 0.17).round() as u32,
        }
    }

    pub fn gif_speed(&self) -> i32 {
        (30.0 - self.quality.min(100) as f32 * 0.29)
            .round()
            .clamp(1.0, 30.0) as i32
    }

    pub fn output_path(&self) -> PathBuf {
        let root = PathBuf::from("exports");
        match self.format {
            ExportFormat::PngSequence => root.join(&self.name),
            _ => root.join(format!("{}.{}", self.name, self.format.extension())),
        }
    }

    pub fn sanitize(&mut self) {
        self.width = (self.width.clamp(160, 3840) / 2) * 2;
        let max_fps = if self.format == ExportFormat::Gif { 50 } else { 60 };
        self.fps = self.fps.clamp(1, max_fps);
        self.start = self.start.max(0.0);
        self.duration = self.duration.max(0.05);
        self.quality = self.quality.min(100);
        self.motion_blur = self.motion_blur.clamp(1, 16);
        self.shutter = self.shutter.clamp(0.0, 1.0);
        for channel in self.background.iter_mut() {
            *channel = channel.clamp(0.0, 1.0);
        }
        if !self.format.supports_transparency() {
            self.transparent = false;
        }
        let cleaned: String = self
            .name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .take(60)
            .collect();
        self.name = if cleaned.is_empty() {
            "export".to_owned()
        } else {
            cleaned
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_follow_sixteen_by_nine_and_are_even() {
        assert_eq!(ExportSettings::height_for(640), 360);
        assert_eq!(ExportSettings::height_for(854), 480);
        assert_eq!(ExportSettings::height_for(1280), 720);
        assert_eq!(ExportSettings::height_for(1920), 1080);
        assert_eq!(ExportSettings::height_for(3840), 2160);
        for width in WIDTH_PRESETS {
            assert_eq!(ExportSettings::height_for(width) % 2, 0);
        }
    }

    #[test]
    fn frame_counts_and_times() {
        let mut settings = ExportSettings::default();
        settings.fps = 30;
        settings.duration = 2.0;
        settings.start = 1.0;
        assert_eq!(settings.frames(), 60);
        assert!((settings.frame_time(0) - 1.0).abs() < 1e-6);
        assert!((settings.frame_time(30) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn single_png_uses_one_frame_at_start() {
        let mut settings = ExportSettings::default();
        settings.format = ExportFormat::Png;
        settings.start = 2.5;
        assert_eq!(settings.frames(), 1);
        assert_eq!(settings.frame_time(0), 2.5);
    }

    #[test]
    fn one_sample_means_no_blur() {
        let settings = ExportSettings::default();
        assert_eq!(settings.effective_samples(), 1);
        assert_eq!(settings.sample_time(1.25, 0), 1.25);
    }

    #[test]
    fn zero_shutter_disables_blur() {
        let mut settings = ExportSettings::default();
        settings.motion_blur = 8;
        settings.shutter = 0.0;
        assert_eq!(settings.effective_samples(), 1);
    }

    #[test]
    fn blur_samples_are_centered_on_the_frame_and_inside_the_shutter() {
        let mut settings = ExportSettings::default();
        settings.fps = 30;
        settings.motion_blur = 4;
        settings.shutter = 0.5;
        let frame = 2.0;
        let times: Vec<f32> = (0..4).map(|s| settings.sample_time(frame, s)).collect();
        let mean: f32 = times.iter().sum::<f32>() / 4.0;
        assert!((mean - frame).abs() < 1e-5);
        let spread = settings.shutter / 30.0;
        for time in &times {
            assert!((time - frame).abs() <= spread * 0.5 + 1e-6);
        }
        assert!(times.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn sample_times_never_go_negative() {
        let mut settings = ExportSettings::default();
        settings.motion_blur = 8;
        settings.shutter = 1.0;
        for sample in 0..8 {
            assert!(settings.sample_time(0.0, sample) >= 0.0);
        }
    }

    #[test]
    fn output_paths_use_the_format_extension() {
        let mut settings = ExportSettings::default();
        settings.name = "shot".to_owned();
        settings.format = ExportFormat::Mp4;
        assert_eq!(settings.output_path(), PathBuf::from("exports").join("shot.mp4"));
        settings.format = ExportFormat::Gif;
        assert_eq!(settings.output_path(), PathBuf::from("exports").join("shot.gif"));
        settings.format = ExportFormat::PngSequence;
        assert_eq!(settings.output_path(), PathBuf::from("exports").join("shot"));
    }

    #[test]
    fn higher_quality_means_a_lower_crf() {
        let mut settings = ExportSettings::default();
        for format in [ExportFormat::Mp4, ExportFormat::WebM] {
            settings.format = format;
            settings.quality = 10;
            let low = settings.crf();
            settings.quality = 90;
            let high = settings.crf();
            assert!(high < low, "{format:?}: {high} vs {low}");
        }
        settings.quality = 100;
        assert!(settings.gif_speed() < 5);
        settings.quality = 0;
        assert_eq!(settings.gif_speed(), 30);
    }

    #[test]
    fn supersampling_depends_on_the_option_and_the_size() {
        let mut settings = ExportSettings::default();
        assert_eq!(settings.supersample(), 2);
        settings.antialias = false;
        assert_eq!(settings.supersample(), 1);
        settings.antialias = true;
        settings.width = 3840;
        assert_eq!(settings.supersample(), 1);
    }

    #[test]
    fn sanitize_fixes_values() {
        let mut settings = ExportSettings::default();
        settings.format = ExportFormat::Mp4;
        settings.width = 1001;
        settings.fps = 500;
        settings.duration = -3.0;
        settings.quality = 999;
        settings.motion_blur = 99;
        settings.shutter = 4.0;
        settings.transparent = true;
        settings.name = "my shot!?".to_owned();
        settings.sanitize();
        assert_eq!(settings.width % 2, 0);
        assert_eq!(settings.fps, 60);
        assert!(settings.duration > 0.0);
        assert_eq!(settings.quality, 100);
        assert_eq!(settings.motion_blur, 16);
        assert_eq!(settings.shutter, 1.0);
        assert!(!settings.transparent);
        assert_eq!(settings.name, "myshot");

        settings.format = ExportFormat::Gif;
        settings.fps = 60;
        settings.sanitize();
        assert_eq!(settings.fps, 50);

        settings.name = "???".to_owned();
        settings.sanitize();
        assert_eq!(settings.name, "export");
    }

    #[test]
    fn transparency_and_ffmpeg_support() {
        assert!(ExportFormat::Png.supports_transparency());
        assert!(ExportFormat::WebM.supports_transparency());
        assert!(!ExportFormat::Mp4.supports_transparency());
        assert!(ExportFormat::Mp4.uses_ffmpeg());
        assert!(ExportFormat::WebM.uses_ffmpeg());
        assert!(!ExportFormat::Gif.uses_ffmpeg());
    }
}