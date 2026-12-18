use super::*;
use std::collections::VecDeque;
type Preview = Option<egui::ColorImage>;
type ResultSlot = (PathBuf, mpsc::Receiver<Preview>);

fn decode(path: &Path) -> Preview {
    use image::ImageDecoder;
    let mut reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    let (w, h) = decoder.dimensions();
    if u64::from(w) * u64::from(h) > 32_000_000 {
        return None;
    }
    let orientation = decoder.orientation().ok();
    let mut image = image::DynamicImage::from_decoder(decoder)
        .ok()?
        .thumbnail(120, 96);
    if let Some(o) = orientation {
        image.apply_orientation(o)
    }
    let rgba = image.into_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        &rgba,
    ))
}

#[derive(Default)]
pub(super) struct Cache {
    entries: VecDeque<(PathBuf, Option<egui::TextureHandle>)>,
    pending: Option<ResultSlot>,
}
impl Cache {
    pub fn poll(&mut self, ctx: &Context) {
        if let Some((path, rx)) = &self.pending {
            let result = match rx.try_recv() {
                Ok(v) => v,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => None,
            };
            let texture =
                result.map(|im| ctx.load_texture("miniatura", im, egui::TextureOptions::LINEAR));
            self.entries.push_front((path.clone(), texture));
            self.entries.truncate(96);
            self.pending = None;
        }
    }
    pub fn paint(&mut self, ui: &egui::Ui, path: &Path, c: egui::Pos2, size: f32) {
        if let Some(i) = self.entries.iter().position(|(p, _)| p == path) {
            if let Some(entry) = self.entries.remove(i) {
                self.entries.push_front(entry)
            }
            if let Some((_, Some(tex))) = self.entries.front() {
                let d = tex.size_vec2();
                let target = d * (size / d.max_elem());
                egui::Image::new(tex)
                    .corner_radius(5)
                    .paint_at(ui, egui::Rect::from_center_size(c, target));
                return;
            }
        } else if self.pending.is_none() {
            let (tx, rx) = mpsc::channel();
            let path = path.to_owned();
            self.pending = Some((path.clone(), rx));
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let _ = tx.send(decode(&path));
                ctx.request_repaint();
            });
        }
        photo_mark(ui, c, size * 0.9);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn landscape_and_invalid() {
        let path = env::temp_dir().join(format!("preview-{}.png", std::process::id()));
        image::DynamicImage::new_rgb8(600, 300).save(&path).unwrap();
        assert_eq!(decode(&path).unwrap().size, [120, 60]);
        fs::write(&path, b"invalid").unwrap();
        assert!(decode(&path).is_none());
        fs::remove_file(path).unwrap();
    }
}
