pub struct Accumulator {
    sums: Vec<u32>,
    count: u32,
}

impl Accumulator {
    pub fn new(pixels: usize) -> Self {
        Self {
            sums: vec![0; pixels * 4],
            count: 0,
        }
    }

    pub fn add(&mut self, rgba: &[u8]) {
        let pixels = self.sums.len() / 4;
        if rgba.len() < pixels * 4 {
            return;
        }
        for i in 0..pixels {
            let o = i * 4;
            let a = rgba[o + 3] as u32;
            self.sums[o] += rgba[o] as u32 * a;
            self.sums[o + 1] += rgba[o + 1] as u32 * a;
            self.sums[o + 2] += rgba[o + 2] as u32 * a;
            self.sums[o + 3] += a;
        }
        self.count += 1;
    }

    pub fn finish(self) -> Vec<u8> {
        let pixels = self.sums.len() / 4;
        let n = self.count.max(1);
        let mut out = vec![0u8; pixels * 4];
        for i in 0..pixels {
            let o = i * 4;
            let weight = self.sums[o + 3];
            if weight > 0 {
                out[o] = ((self.sums[o] + weight / 2) / weight) as u8;
                out[o + 1] = ((self.sums[o + 1] + weight / 2) / weight) as u8;
                out[o + 2] = ((self.sums[o + 2] + weight / 2) / weight) as u8;
            }
            out[o + 3] = ((weight + n / 2) / n) as u8;
        }
        out
    }
}

pub fn downscale(rgba: &[u8], width: u32, height: u32, factor: u32) -> Vec<u8> {
    if factor <= 1 {
        return rgba.to_vec();
    }
    let out_width = width / factor;
    let out_height = height / factor;
    let mut out = vec![0u8; (out_width * out_height * 4) as usize];
    let n = factor * factor;

    for oy in 0..out_height {
        for ox in 0..out_width {
            let (mut sr, mut sg, mut sb, mut sa) = (0u32, 0u32, 0u32, 0u32);
            for dy in 0..factor {
                for dx in 0..factor {
                    let x = ox * factor + dx;
                    let y = oy * factor + dy;
                    let i = ((y * width + x) * 4) as usize;
                    let a = rgba[i + 3] as u32;
                    sr += rgba[i] as u32 * a;
                    sg += rgba[i + 1] as u32 * a;
                    sb += rgba[i + 2] as u32 * a;
                    sa += a;
                }
            }
            let o = ((oy * out_width + ox) * 4) as usize;
            if sa > 0 {
                out[o] = ((sr + sa / 2) / sa) as u8;
                out[o + 1] = ((sg + sa / 2) / sa) as u8;
                out[o + 2] = ((sb + sa / 2) / sa) as u8;
            }
            out[o + 3] = ((sa + n / 2) / n) as u8;
        }
    }
    out
}

pub fn flip_rows(rgba: &mut [u8], width: u32, height: u32) {
    let row = (width * 4) as usize;
    let height = height as usize;
    if rgba.len() < row * height {
        return;
    }
    for y in 0..height / 2 {
        let top = y * row;
        let bottom = (height - 1 - y) * row;
        for x in 0..row {
            rgba.swap(top + x, bottom + x);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averaging_black_and_white_gives_gray() {
        let mut accumulator = Accumulator::new(1);
        accumulator.add(&[0, 0, 0, 255]);
        accumulator.add(&[255, 255, 255, 255]);
        let out = accumulator.finish();
        assert!((out[0] as i32 - 128).abs() <= 1);
        assert_eq!(out[3], 255);
    }

    #[test]
    fn transparent_samples_do_not_darken_the_color() {
        let mut accumulator = Accumulator::new(1);
        accumulator.add(&[0, 0, 0, 0]);
        accumulator.add(&[255, 255, 255, 255]);
        let out = accumulator.finish();
        assert_eq!(out[0], 255);
        assert!((out[3] as i32 - 128).abs() <= 1);
    }

    #[test]
    fn a_single_sample_is_unchanged() {
        let mut accumulator = Accumulator::new(2);
        let source = [10, 20, 30, 255, 200, 100, 50, 255];
        accumulator.add(&source);
        assert_eq!(accumulator.finish(), source.to_vec());
    }

    #[test]
    fn fully_transparent_stays_transparent() {
        let mut accumulator = Accumulator::new(1);
        accumulator.add(&[9, 9, 9, 0]);
        accumulator.add(&[9, 9, 9, 0]);
        assert_eq!(accumulator.finish(), vec![0, 0, 0, 0]);
    }

    #[test]
    fn short_input_is_ignored() {
        let mut accumulator = Accumulator::new(2);
        accumulator.add(&[1, 2, 3, 255]);
        accumulator.add(&[255, 255, 255, 255, 255, 255, 255, 255]);
        let out = accumulator.finish();
        assert_eq!(out, vec![255; 8]);
    }

    #[test]
    fn downscale_averages_blocks() {
        let source = [
            0, 0, 0, 255, 255, 255, 255, 255, //
            255, 255, 255, 255, 0, 0, 0, 255,
        ];
        let out = downscale(&source, 2, 2, 2);
        assert_eq!(out.len(), 4);
        assert!((out[0] as i32 - 128).abs() <= 1);
        assert_eq!(out[3], 255);
    }

    #[test]
    fn downscale_by_one_copies() {
        let source = vec![1, 2, 3, 4, 5, 6, 7, 8];
        assert_eq!(downscale(&source, 2, 1, 1), source);
    }

    #[test]
    fn flipping_reverses_the_rows() {
        let mut data = vec![
            1, 1, 1, 1, 2, 2, 2, 2, //
            3, 3, 3, 3, 4, 4, 4, 4, //
            5, 5, 5, 5, 6, 6, 6, 6,
        ];
        flip_rows(&mut data, 2, 3);
        assert_eq!(
            data,
            vec![
                5, 5, 5, 5, 6, 6, 6, 6, //
                3, 3, 3, 3, 4, 4, 4, 4, //
                1, 1, 1, 1, 2, 2, 2, 2,
            ]
        );
    }
}