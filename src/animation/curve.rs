use serde::{Deserialize, Serialize};

use super::easing::Easing;

const TIME_EPSILON: f32 = 1e-4;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keyframe {
    pub time: f32,
    pub value: f32,
    pub easing: Easing,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Curve {
    keys: Vec<Keyframe>,
}

impl Curve {
    pub fn keys(&self) -> &[Keyframe] {
        &self.keys
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    pub fn start_time(&self) -> Option<f32> {
        self.keys.first().map(|k| k.time)
    }

    pub fn end_time(&self) -> Option<f32> {
        self.keys.last().map(|k| k.time)
    }

    pub fn key_at(&self, time: f32) -> Option<usize> {
        self.keys
            .iter()
            .position(|k| (k.time - time).abs() < TIME_EPSILON)
    }

    pub fn set_key(&mut self, time: f32, value: f32, easing: Easing) -> Option<usize> {
        if !time.is_finite() || !value.is_finite() {
            return None;
        }
        let key = Keyframe {
            time: time.max(0.0),
            value,
            easing,
        };
        if let Some(index) = self.key_at(key.time) {
            self.keys[index] = key;
            return Some(index);
        }
        let index = self.keys.partition_point(|k| k.time < key.time);
        self.keys.insert(index, key);
        Some(index)
    }

    pub fn remove_key(&mut self, index: usize) -> Option<Keyframe> {
        if index < self.keys.len() {
            Some(self.keys.remove(index))
        } else {
            None
        }
    }

    pub fn move_key(&mut self, index: usize, new_time: f32) -> Option<usize> {
        if index >= self.keys.len() || !new_time.is_finite() {
            return None;
        }
        let key = self.keys.remove(index);
        self.set_key(new_time, key.value, key.easing)
    }

    pub fn set_easing(&mut self, index: usize, easing: Easing) -> bool {
        match self.keys.get_mut(index) {
            Some(key) => {
                key.easing = easing;
                true
            }
            None => false,
        }
    }

    pub fn evaluate(&self, time: f32) -> Option<f32> {
        let first = self.keys.first()?;
        let last = self.keys.last()?;
        if time.is_nan() || time <= first.time {
            return Some(first.value);
        }
        if time >= last.time {
            return Some(last.value);
        }
        let upper = self.keys.partition_point(|k| k.time <= time);
        let a = self.keys[upper - 1];
        let b = self.keys[upper];
        let progress = ((time - a.time) / (b.time - a.time)).clamp(0.0, 1.0);
        Some(a.value + (b.value - a.value) * a.easing.apply(progress))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn times(curve: &Curve) -> Vec<f32> {
        curve.keys().iter().map(|k| k.time).collect()
    }

    #[test]
    fn empty_curve_has_no_value() {
        assert_eq!(Curve::default().evaluate(1.0), None);
    }

    #[test]
    fn single_key_holds_everywhere() {
        let mut curve = Curve::default();
        curve.set_key(1.0, 5.0, Easing::Linear);
        assert_eq!(curve.evaluate(0.0), Some(5.0));
        assert_eq!(curve.evaluate(1.0), Some(5.0));
        assert_eq!(curve.evaluate(9.0), Some(5.0));
    }

    #[test]
    fn keys_stay_sorted() {
        let mut curve = Curve::default();
        curve.set_key(2.0, 0.0, Easing::Linear);
        curve.set_key(0.0, 0.0, Easing::Linear);
        curve.set_key(1.0, 0.0, Easing::Linear);
        assert_eq!(times(&curve), vec![0.0, 1.0, 2.0]);
    }

    #[test]
    fn same_time_replaces_key() {
        let mut curve = Curve::default();
        curve.set_key(1.0, 1.0, Easing::Linear);
        curve.set_key(1.00001, 2.0, Easing::Bounce);
        assert_eq!(curve.len(), 1);
        assert_eq!(curve.keys()[0].value, 2.0);
        assert_eq!(curve.keys()[0].easing, Easing::Bounce);
    }

    #[test]
    fn holds_before_first_and_after_last() {
        let mut curve = Curve::default();
        curve.set_key(1.0, 10.0, Easing::Linear);
        curve.set_key(3.0, 30.0, Easing::Linear);
        assert_eq!(curve.evaluate(0.0), Some(10.0));
        assert_eq!(curve.evaluate(5.0), Some(30.0));
    }

    #[test]
    fn linear_interpolation() {
        let mut curve = Curve::default();
        curve.set_key(0.0, 0.0, Easing::Linear);
        curve.set_key(2.0, 100.0, Easing::Linear);
        assert!(close(curve.evaluate(1.0).unwrap(), 50.0));
        assert!(close(curve.evaluate(0.5).unwrap(), 25.0));
    }

    #[test]
    fn segment_uses_easing_of_its_start_key() {
        let mut eased_first = Curve::default();
        eased_first.set_key(0.0, 0.0, Easing::EaseIn);
        eased_first.set_key(2.0, 100.0, Easing::Linear);
        assert!(close(eased_first.evaluate(1.0).unwrap(), 25.0));

        let mut eased_last = Curve::default();
        eased_last.set_key(0.0, 0.0, Easing::Linear);
        eased_last.set_key(2.0, 100.0, Easing::EaseIn);
        assert!(close(eased_last.evaluate(1.0).unwrap(), 50.0));
    }

    #[test]
    fn multiple_segments() {
        let mut curve = Curve::default();
        curve.set_key(0.0, 0.0, Easing::Linear);
        curve.set_key(1.0, 10.0, Easing::Linear);
        curve.set_key(2.0, 0.0, Easing::Linear);
        assert!(close(curve.evaluate(0.5).unwrap(), 5.0));
        assert!(close(curve.evaluate(1.5).unwrap(), 5.0));
    }

    #[test]
    fn move_key_reorders_and_replaces() {
        let mut curve = Curve::default();
        curve.set_key(0.0, 0.0, Easing::Linear);
        curve.set_key(1.0, 10.0, Easing::Linear);
        curve.set_key(2.0, 20.0, Easing::Linear);

        assert_eq!(curve.move_key(0, 1.5), Some(1));
        assert_eq!(times(&curve), vec![1.0, 1.5, 2.0]);

        assert_eq!(curve.move_key(0, 2.0), Some(1));
        assert_eq!(times(&curve), vec![1.5, 2.0]);
        assert_eq!(curve.keys()[1].value, 10.0);
    }

    #[test]
    fn remove_key_handles_bad_index() {
        let mut curve = Curve::default();
        curve.set_key(0.0, 1.0, Easing::Linear);
        assert!(curve.remove_key(5).is_none());
        assert_eq!(curve.remove_key(0).map(|k| k.value), Some(1.0));
        assert!(curve.is_empty());
    }

    #[test]
    fn non_finite_input_is_ignored() {
        let mut curve = Curve::default();
        assert_eq!(curve.set_key(f32::NAN, 1.0, Easing::Linear), None);
        assert_eq!(curve.set_key(1.0, f32::INFINITY, Easing::Linear), None);
        assert!(curve.is_empty());
    }

    #[test]
    fn negative_time_is_clamped_to_zero() {
        let mut curve = Curve::default();
        curve.set_key(-1.0, 3.0, Easing::Linear);
        assert_eq!(curve.keys()[0].time, 0.0);
    }

    #[test]
    fn set_easing_changes_the_segment() {
        let mut curve = Curve::default();
        curve.set_key(0.0, 0.0, Easing::Linear);
        curve.set_key(2.0, 100.0, Easing::Linear);
        assert!(curve.set_easing(0, Easing::EaseOut));
        assert!(!curve.set_easing(9, Easing::EaseOut));
        assert!(close(curve.evaluate(1.0).unwrap(), 75.0));
    }
}
