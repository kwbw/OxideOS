//! Static Crystal wallpaper. Generated once in CI, no resident process.
use image::{Rgb, RgbImage};

fn shade(x: f32, y: f32) -> Rgb<u8> {
    let beam = |v: f32| (-v * v).exp();
    let glow = beam((x - 0.82) * 2.3) * beam((y - 0.47) * 1.9);
    let mut color = [
        3. + glow * 3.,
        22. + glow * 84. + x * 24.,
        36. + glow * 92. + x * 25.,
    ];
    for (i, (base, slope, wave, phase, thick)) in [
        (1.12, 1.13, 0.108, 0.2, 0.15),
        (1.40, 1.34, 0.155, 1.2, 0.24),
        (0.96, 0.57, 0.151, 0.7, 0.16),
        (1.65, 1.47, 0.185, -0.6, 0.26),
        (1.06, 0.38, 0.084, 1.4, 0.13),
        (1.54, 0.85, 0.128, 0.5, 0.25),
    ]
    .into_iter()
    .enumerate()
    {
        let bend = (x * 7.6 + phase).sin();
        let d = y - (base - slope * x + wave * bend);
        let width = thick * (1.04 + 0.92 * (x * 8.4 - phase * 2.).cos());
        let t = d / width;
        let light = 0.48 + 0.50 * (x * 15. + phase * 5. + i as f32).sin();
        let rim = beam(d * 870.) + 0.55 * beam((d - width) * 760.);
        let bloom = beam(d * 66.) * (0.07 + 0.39 * light);
        let fade = ((x - 0.19) * 3.).clamp(0., 1.);
        let mut spec = rim * (0.38 + light * 0.62) + bloom;
        if (0.0..=1.0).contains(&t) {
            let caustic = beam((t - 0.11 - 0.44 * (x * 9. + phase).sin()) * 9.);
            let reflection = beam((t - 0.08) * 5.) + 0.62 * beam((t - 0.97) * 10.);
            let g = (0.35 + light * 0.7) * (0.48 + reflection * 0.66 + caustic * 0.53);
            for (v, a) in color.iter_mut().zip([8., 181., 191.]) {
                *v = *v * (1. - 0.7 * fade) + a * g * fade;
            }
            spec += caustic * light * 0.54 + reflection * light * 0.26;
        }
        for (v, a) in color.iter_mut().zip([182., 236., 243.]) {
            *v += spec * a * fade;
        }
    }
    Rgb(color.map(|v| v as u8))
}
fn main() {
    let img = RgbImage::from_fn(2560, 1440, |x, y| shade(x as f32 / 2560., y as f32 / 1440.));
    img.save("captures/Crystal.png").unwrap();
    img.save("crystal.bmp").unwrap();
}
