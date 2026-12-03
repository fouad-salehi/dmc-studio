use std::f32::consts::PI;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Easing {
    #[default]
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Cubic,
    Back,
    Elastic,
    Bounce,
}

impl Easing {
    pub const ALL: [Easing; 8] = [
        Easing::Linear,
        Easing::EaseIn,
        Easing::EaseOut,
        Easing::EaseInOut,
        Easing::Cubic,
        Easing::Back,
        Easing::Elastic,
        Easing::Bounce,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Easing::Linear => "Linear",
            Easing::EaseIn => "Ease In",
            Easing::EaseOut => "Ease Out",
            Easing::EaseInOut => "Ease In Out",
            Easing::Cubic => "Cubic",
            Easing::Back => "Back",
            Easing::Elastic => "Elastic",
            Easing::Bounce => "Bounce",
        }
    }

    pub fn apply(self, t: f32) -> f32 {
        if t.is_nan() || t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        match self {
            Easing::Linear => t,
            Easing::EaseIn => t * t,
            Easing::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Easing::Cubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Easing::Back => {
                let c1 = 1.70158_f32;
                let c3 = c1 + 1.0;
                let x = t - 1.0;
                1.0 + c3 * x.powi(3) + c1 * x.powi(2)
            }
            Easing::Elastic => {
                let c4 = 2.0 * PI / 3.0;
                2.0_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
            }
            Easing::Bounce => bounce_out(t),
        }
    }
}

fn bounce_out(t: f32) -> f32 {
    let n1 = 7.5625_f32;
    let d1 = 2.75_f32;
    if t < 1.0 / d1 {
        n1 * t * t
    } else if t < 2.0 / d1 {
        let t = t - 1.5 / d1;
        n1 * t * t + 0.75
    } else if t < 2.5 / d1 {
        let t = t - 2.25 / d1;
        n1 * t * t + 0.9375
    } else {
        let t = t - 2.625 / d1;
        n1 * t * t + 0.984375
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples() -> impl Iterator<Item = f32> {
        (0..=100).map(|i| i as f32 / 100.0)
    }

    #[test]
    fn endpoints_are_exact() {
        for easing in Easing::ALL {
            assert_eq!(easing.apply(0.0), 0.0, "{easing:?}");
            assert_eq!(easing.apply(1.0), 1.0, "{easing:?}");
        }
    }

    #[test]
    fn input_outside_range_is_clamped() {
        for easing in Easing::ALL {
            assert_eq!(easing.apply(-3.0), 0.0, "{easing:?}");
            assert_eq!(easing.apply(7.0), 1.0, "{easing:?}");
            assert_eq!(easing.apply(f32::NAN), 0.0, "{easing:?}");
        }
    }

    #[test]
    fn smooth_curves_are_monotonic() {
        for easing in [
            Easing::Linear,
            Easing::EaseIn,
            Easing::EaseOut,
            Easing::EaseInOut,
            Easing::Cubic,
        ] {
            let mut previous = 0.0_f32;
            for t in samples() {
                let value = easing.apply(t);
                assert!(value >= previous - 1e-6, "{easing:?} at {t}");
                previous = value;
            }
        }
    }

    #[test]
    fn known_midpoints() {
        assert!((Easing::Linear.apply(0.5) - 0.5).abs() < 1e-6);
        assert!((Easing::EaseIn.apply(0.5) - 0.25).abs() < 1e-6);
        assert!((Easing::EaseOut.apply(0.5) - 0.75).abs() < 1e-6);
        assert!((Easing::EaseInOut.apply(0.5) - 0.5).abs() < 1e-6);
        assert!((Easing::Cubic.apply(0.5) - 0.5).abs() < 1e-6);
        assert!((Easing::Cubic.apply(0.25) - 0.0625).abs() < 1e-6);
    }

    #[test]
    fn back_and_elastic_overshoot() {
        for easing in [Easing::Back, Easing::Elastic] {
            let peak = samples().map(|t| easing.apply(t)).fold(0.0_f32, f32::max);
            assert!(peak > 1.0, "{easing:?} peak {peak}");
        }
    }

    #[test]
    fn bounce_stays_in_range() {
        for t in samples() {
            let value = Easing::Bounce.apply(t);
            assert!((0.0..=1.0001).contains(&value), "bounce at {t} = {value}");
        }
    }
}
