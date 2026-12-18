//! Produce synthetic colour and geometry charts for the Windows VM package.
use image::{Rgb, RgbImage};
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Falta la carpeta de salida")?,
    );
    fs::create_dir_all(path.join("Subcarpeta"))?;
    for (name, w, h) in [
        ("01 - Horizonte.png", 1600u32, 900u32),
        ("02 - Vertical.png", 720, 1280),
        ("Subcarpeta/03 - Cuadrícula.png", 512, 512),
    ] {
        let im = RgbImage::from_fn(w, h, |x, y| {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let mut color = [
                (32. + 170. * u) as u8,
                (95. + 144. * v) as u8,
                (235. - 82. * u) as u8,
            ];
            if w == h {
                color = if (x / 64 + y / 64) % 2 == 0 {
                    [238, 245, 255]
                } else {
                    [19, 96, 187]
                };
            }
            let dx = x as i32 - w as i32 / 2;
            let dy = y as i32 - h as i32 / 2;
            let r = w.min(h) as i32 / 4;
            if ((dx * dx + dy * dy) - r * r).abs() < r * 5 {
                color = [255; 3];
            }
            if x < 60 && y < 60 {
                color = [255, 185, 25];
            }
            Rgb(color)
        });
        im.save(path.join(name))?;
    }
    Ok(())
}
