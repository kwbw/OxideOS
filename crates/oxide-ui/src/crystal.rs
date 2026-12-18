//! One icon source for Explorer resources, windows and pinned apps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glyph {
    Start,
    Files,
    Photos,
    Browser,
    Writer,
    Monitor,
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let x = ((a >> shift) & 255) as f32;
        let y = ((b >> shift) & 255) as f32;
        ((x + (y - x) * t.clamp(0., 1.)) as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}
impl Glyph {
    fn pixel(self, x: f32, y: f32) -> Option<u32> {
        let round = |l: f32, t: f32, r: f32, b: f32, d: f32| {
            let dx = x - x.clamp(l + d, r - d);
            let dy = y - y.clamp(t + d, b - d);
            dx * dx + dy * dy <= d * d
        };
        let u = x - 32.;
        let v = y - 32.;
        let radius = u.hypot(v);
        let light = (x + y * 1.4) / 151.;
        Some(match self {
            Self::Start => {
                let h = u.abs().max(0.5 * u.abs() + 0.866 * v.abs());
                if !(13.0..=26.).contains(&h) {
                    return None;
                }
                let angle = (v.atan2(u) / std::f32::consts::FRAC_PI_3).floor() as i32;
                let tint = [0x00afab, 0x24dfce, 0x0a9798, 0x00838b, 0x00c9b0, 0x40ebd7]
                    [(angle + 3).rem_euclid(6) as usize];
                mix(tint, 0x084d66, (h - 13.) / 45.)
            }
            Self::Files => {
                if round(2., 17., 62., 56., 6.) {
                    mix(0x60fff0, 0x009c97, light)
                } else if round(2., 8., 29., 34., 5.) || round(2., 13., 61., 42., 5.) {
                    mix(0x00857d, 0x03beaa, x / 64.)
                } else {
                    return None;
                }
            }
            Self::Photos => {
                if !round(3., 5., 61., 59., 10.) {
                    return None;
                }
                if (x - 44.).hypot(y - 19.) < 5. {
                    0xfffecc
                } else if y > 32. + (x - 43.).abs() * 0.85 {
                    mix(0x00bace, 0x0944bc, y / 65.)
                } else if y > 25. + (x - 21.).abs() * 1.08 {
                    mix(0x00dbfe, 0x045fec, y / 64.)
                } else {
                    mix(0x49caff, 0x2142c7, light)
                }
            }
            Self::Browser => {
                if radius > 29. {
                    return None;
                }
                if radius > 24.
                    || ((u / 14.).hypot(v / 26.) - 1.).abs() < 0.088
                    || u.abs() < 1.5
                    || v.abs() < 1.5
                    || (v.abs() - 12.).abs() < 1.4
                {
                    mix(0x96fff3, 0x00acb2, light)
                } else {
                    mix(0x08afb2, 0x00556e, light)
                }
            }
            Self::Writer => {
                if !round(9., 2., 55., 62., 6.) || x - y > 38. {
                    return None;
                }
                if x > 39. && y < 17. {
                    0x9be8ff
                } else if [25., 33., 41., 49.]
                    .iter()
                    .any(|&k| round(17., k - 1.6, if k == 49. { 36. } else { 47. }, k + 1.6, 1.5))
                {
                    0xffffff
                } else {
                    mix(0x54c9ff, 0x0045bc, light)
                }
            }
            Self::Monitor => {
                if round(2., 6., 62., 49., 6.) {
                    let points = [
                        (8., 29.),
                        (20., 29.),
                        (25., 16.),
                        (32., 40.),
                        (39., 23.),
                        (43., 29.),
                        (56., 29.),
                    ];
                    if points.windows(2).any(|p| {
                        let [(a, b), (c, d)] = [p[0], p[1]];
                        let t = (((x - a) * (c - a) + (y - b) * (d - b))
                            / ((c - a) * (c - a) + (d - b) * (d - b)))
                            .clamp(0., 1.);
                        (x - a - t * (c - a)).hypot(y - b - t * (d - b)) < 1.8
                    }) {
                        0x33ffe0
                    } else if round(4., 8., 60., 47., 4.) {
                        mix(0x295061, 0x071420, light)
                    } else {
                        0x729aa9
                    }
                } else if round(27., 48., 37., 58., 1.) || round(17., 56., 47., 60., 2.) {
                    0x729aa9
                } else {
                    return None;
                }
            }
        })
    }
    pub fn rgba(self, n: usize) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(n * n * 4);
        for y in 0..n {
            for x in 0..n {
                let mut sum = [0u32; 3];
                let mut count = 0;
                for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    if let Some(rgb) = self.pixel(
                        (x as f32 + dx) * 64. / n as f32,
                        (y as f32 + dy) * 64. / n as f32,
                    ) {
                        for (s, k) in sum.iter_mut().zip([16, 8, 0]) {
                            *s += (rgb >> k) & 255;
                        }
                        count += 1;
                    }
                }
                bytes.extend(sum.map(|c| (c / count.max(1)) as u8));
                bytes.push((count * 255 / 4) as u8);
            }
        }
        bytes
    }
}
