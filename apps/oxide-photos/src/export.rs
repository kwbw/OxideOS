use super::*;
use image::{RgbaImage, imageops};
use std::{io::BufWriter, sync::Arc};

fn save(pixels: &RgbaImage, turns: u8, dest: &Path) -> Result<(), String> {
    if !dest
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(std::ffi::OsStr::new("png")))
    {
        return Err("El nombre debe terminar en .png".into());
    }
    let rotated;
    let result = match turns % 4 {
        0 => pixels,
        n => {
            rotated = match n {
                1 => imageops::rotate90(pixels),
                2 => imageops::rotate180(pixels),
                _ => imageops::rotate270(pixels),
            };
            &rotated
        }
    };
    let file = fs::File::create_new(dest).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => "Ese archivo ya existe. Elige otro nombre.".to_owned(),
        _ => e.to_string(),
    })?;
    let mut writer = BufWriter::new(file);
    result
        .write_to(&mut writer, image::ImageFormat::Png)
        .map_err(|e| format!("PNG incompleto · {e}"))?;
    let file = writer.into_inner().map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())
}

#[derive(Default)]
pub struct Export {
    pub source: Option<Arc<RgbaImage>>,
    job: Option<mpsc::Receiver<Result<PathBuf, String>>>,
    message: String,
}
impl Export {
    pub fn start(&mut self, ctx: &Context, path: &Path, turns: u8) {
        let Some(source) = self.source.clone() else {
            return;
        };
        if self.job.is_some() {
            return;
        }
        let name = format!(
            "{} - copia.png",
            path.file_stem().unwrap_or_default().to_string_lossy()
        );
        let Some(dest) = rfd::FileDialog::new()
            .set_title("Exportar a un PNG nuevo")
            .set_file_name(name)
            .add_filter("PNG", &["png"])
            .save_file()
        else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        self.job = Some(rx);
        self.message.clear();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(save(&source, turns, &dest).map(|_| dest));
            ctx.request_repaint();
        });
    }
    pub fn status(&mut self, ctx: &Context) {
        if let Some(job) = &self.job {
            match job.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {
                    egui::TopBottomPanel::bottom("exporting").show(ctx, |ui| {
                        ui.spinner();
                        ui.label("Exportando PNG…");
                    });
                    return;
                }
                Ok(Ok(p)) => self.message = format!("Copia guardada · {}", p.display()),
                Ok(Err(e)) => self.message = e,
                Err(_) => self.message = "Exportación interrumpida".into(),
            }
            self.job = None;
        }
        if !self.message.is_empty() {
            egui::TopBottomPanel::bottom("export-result")
                .frame(bar(ctx))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("Cerrar").clicked() {
                            self.message.clear()
                        }
                        ui.add(egui::Label::new(&self.message).truncate())
                            .on_hover_text(&self.message);
                    });
                });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exported_rotation_keeps_source_and_alpha() {
        let dir = std::env::temp_dir().join(format!("oxide-export-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let p = dir.join("original.png");
        let dest = dir.join("copia.png");
        let mut img = RgbaImage::new(3, 2);
        let pixel = image::Rgba([250, 10, 100, 128]);
        img.put_pixel(0, 0, pixel);
        img.save(&p).unwrap();
        let before = fs::read(&p).unwrap();
        assert!(save(&img, 1, &p).is_err());
        assert!(save(&img, 0, &dir.join("bad.jpg")).is_err());
        save(&img, 1, &dest).unwrap();
        let out = image::open(&dest).unwrap().into_rgba8();
        assert_eq!(out.dimensions(), (2, 3));
        assert_eq!(*out.get_pixel(1, 0), pixel);
        assert_eq!(before, fs::read(&p).unwrap());
        fs::remove_file(p).unwrap();
        fs::remove_file(dest).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
