use serde::{Deserialize, Serialize};

const MAX_CHARS: usize = 200;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealStyle {
    #[default]
    None,
    Typewriter,
    Fade,
    FadeLetters,
}

impl RevealStyle {
    pub const ALL: [RevealStyle; 4] = [
        RevealStyle::None,
        RevealStyle::Typewriter,
        RevealStyle::Fade,
        RevealStyle::FadeLetters,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RevealStyle::None => "None",
            RevealStyle::Typewriter => "Typewriter",
            RevealStyle::Fade => "Fade",
            RevealStyle::FadeLetters => "Fade Letters",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextSettings {
    pub content: String,
    pub size: f32,
    pub style: RevealStyle,
    pub start: f32,
    pub duration: f32,
}

impl Default for TextSettings {
    fn default() -> Self {
        Self {
            content: "Hello".to_owned(),
            size: 64.0,
            style: RevealStyle::None,
            start: 0.0,
            duration: 1.5,
        }
    }
}

impl TextSettings {
    pub fn progress(&self, time: f32) -> f32 {
        if self.style == RevealStyle::None {
            return 1.0;
        }
        if !time.is_finite() || time < self.start {
            return 0.0;
        }
        if self.duration <= 0.0 {
            return 1.0;
        }
        ((time - self.start) / self.duration).clamp(0.0, 1.0)
    }

    pub fn letter_alphas(&self, time: f32) -> Vec<f32> {
        let count = self.content.chars().count();
        if count == 0 {
            return Vec::new();
        }
        let progress = self.progress(time);
        match self.style {
            RevealStyle::None => vec![1.0; count],
            RevealStyle::Fade => vec![progress; count],
            RevealStyle::Typewriter => {
                let shown = (progress * count as f32).floor() as usize;
                (0..count)
                    .map(|i| if i < shown { 1.0 } else { 0.0 })
                    .collect()
            }
            RevealStyle::FadeLetters => (0..count)
                .map(|i| (progress * count as f32 - i as f32).clamp(0.0, 1.0))
                .collect(),
        }
    }

    pub fn estimated_size(&self) -> [f32; 2] {
        let count = self.content.chars().count().max(1) as f32;
        [count * self.size * 0.55, self.size * 1.25]
    }

    pub fn sanitize(&mut self) {
        self.size = self.size.clamp(4.0, 400.0);
        self.start = self.start.max(0.0);
        self.duration = self.duration.max(0.0);
        if self.content.chars().count() > MAX_CHARS {
            self.content = self.content.chars().take(MAX_CHARS).collect();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn sample(style: RevealStyle) -> TextSettings {
        TextSettings {
            content: "abcd".to_owned(),
            style,
            start: 1.0,
            duration: 2.0,
            ..TextSettings::default()
        }
    }

    #[test]
    fn none_style_is_always_fully_visible() {
        let text = sample(RevealStyle::None);
        assert_eq!(text.letter_alphas(0.0), vec![1.0; 4]);
        assert_eq!(text.letter_alphas(99.0), vec![1.0; 4]);
    }

    #[test]
    fn nothing_is_visible_before_start() {
        for style in [RevealStyle::Typewriter, RevealStyle::Fade, RevealStyle::FadeLetters] {
            let text = sample(style);
            assert_eq!(text.letter_alphas(0.5), vec![0.0; 4], "{style:?}");
        }
    }

    #[test]
    fn everything_is_visible_after_the_reveal() {
        for style in [RevealStyle::Typewriter, RevealStyle::Fade, RevealStyle::FadeLetters] {
            let text = sample(style);
            assert_eq!(text.letter_alphas(3.0), vec![1.0; 4], "{style:?}");
            assert_eq!(text.letter_alphas(30.0), vec![1.0; 4], "{style:?}");
        }
    }

    #[test]
    fn typewriter_reveals_letters_in_order() {
        let text = sample(RevealStyle::Typewriter);
        assert_eq!(text.letter_alphas(1.0), vec![0.0; 4]);
        assert_eq!(text.letter_alphas(2.0), vec![1.0, 1.0, 0.0, 0.0]);
        assert_eq!(text.letter_alphas(2.5), vec![1.0, 1.0, 1.0, 0.0]);
    }

    #[test]
    fn fade_letters_ramps_through_the_text() {
        let text = sample(RevealStyle::FadeLetters);
        let alphas = text.letter_alphas(1.75);
        assert!(close(alphas[0], 1.0));
        assert!(close(alphas[1], 0.5));
        assert!(close(alphas[2], 0.0));
        assert!(close(alphas[3], 0.0));
    }

    #[test]
    fn fade_gives_every_letter_the_same_alpha() {
        let text = sample(RevealStyle::Fade);
        let alphas = text.letter_alphas(1.5);
        assert_eq!(alphas.len(), 4);
        for alpha in alphas {
            assert!(close(alpha, 0.25));
        }
    }

    #[test]
    fn zero_duration_reveals_instantly() {
        let mut text = sample(RevealStyle::Typewriter);
        text.duration = 0.0;
        assert_eq!(text.letter_alphas(0.99), vec![0.0; 4]);
        assert_eq!(text.letter_alphas(1.0), vec![1.0; 4]);
    }

    #[test]
    fn empty_content_has_no_letters() {
        let mut text = sample(RevealStyle::Fade);
        text.content.clear();
        assert!(text.letter_alphas(2.0).is_empty());
    }

    #[test]
    fn letters_are_counted_not_bytes() {
        let mut text = sample(RevealStyle::None);
        text.content = "héllo".to_owned();
        assert_eq!(text.letter_alphas(0.0).len(), 5);
    }

    #[test]
    fn estimated_size_grows_with_length_and_size() {
        let mut text = TextSettings::default();
        let small = text.estimated_size();
        text.content.push_str(" world");
        let longer = text.estimated_size();
        assert!(longer[0] > small[0]);
        text.size = 128.0;
        let bigger = text.estimated_size();
        assert!(bigger[1] > longer[1]);
    }

    #[test]
    fn sanitize_clamps_values_and_length() {
        let mut text = TextSettings::default();
        text.size = 9999.0;
        text.start = -3.0;
        text.duration = -1.0;
        text.content = "x".repeat(500);
        text.sanitize();
        assert_eq!(text.size, 400.0);
        assert_eq!(text.start, 0.0);
        assert_eq!(text.duration, 0.0);
        assert_eq!(text.content.chars().count(), 200);
    }
}