use super::*;
use std::{
    os::windows::fs::MetadataExt,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
const LIMIT: usize = 2000;
const FOLDERS: usize = 50000;
#[derive(Default)]
struct Matches {
    hits: Vec<PathBuf>,
    skipped: usize,
    capped: bool,
}
fn collect(root: &Path, q: &str, stop: &AtomicBool) -> Matches {
    let mut found = Matches::default();
    let q = q.trim().to_lowercase();
    if q.is_empty() {
        return found;
    }
    let mut todo = vec![root.to_path_buf()];
    let mut count = 1;
    while let Some(dir) = todo.pop() {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let Ok(items) = fs::read_dir(dir) else {
            found.skipped += 1;
            continue;
        };
        for entry in items {
            if stop.load(Ordering::Relaxed) {
                return found;
            }
            let Ok(f) = entry else {
                found.skipped += 1;
                continue;
            };
            let Ok(m) = f.metadata() else {
                found.skipped += 1;
                continue;
            };
            if m.file_attributes() & 0x400 != 0 || ops::in_bin(&f.path()) {
                found.skipped += 1;
                continue;
            }
            if m.is_dir() {
                if count < FOLDERS {
                    todo.push(f.path());
                    count += 1
                } else {
                    found.capped = true
                }
            }
            if f.file_name().to_string_lossy().to_lowercase().contains(&q) {
                found.hits.push(f.path());
                if found.hits.len() >= LIMIT {
                    found.capped = true;
                    return found;
                }
            }
        }
    }
    found.hits.sort();
    found
}
pub struct Search {
    root: PathBuf,
    query: String,
    stop: Arc<AtomicBool>,
    rx: mpsc::Receiver<Matches>,
    result: Option<Matches>,
    pub closed: bool,
}
impl Drop for Search {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
impl Search {
    pub fn new(ctx: &Context, root: &Path, query: &str) -> Self {
        let (tx, rx) = mpsc::channel();
        let this = Self {
            root: root.to_owned(),
            query: query.to_owned(),
            stop: Arc::new(AtomicBool::new(false)),
            rx,
            result: None,
            closed: false,
        };
        let (root, query, ctx, stop) = (
            root.to_owned(),
            query.to_owned(),
            ctx.clone(),
            this.stop.clone(),
        );
        std::thread::spawn(move || {
            let _ = tx.send(collect(&root, &query, &stop));
            ctx.request_repaint()
        });
        this
    }
    pub fn show(&mut self, ctx: &Context) -> Option<PathBuf> {
        let mut choice = None;
        if self.result.is_none() {
            match self.rx.try_recv() {
                Ok(r) => self.result = Some(r),
                Err(mpsc::TryRecvError::Disconnected) => self.closed = true,
                _ => {}
            }
        }
        let response = egui::Modal::new("recursive".into()).show(ctx, |ui| {
            ui.set_width(540.);
            ui.heading("Buscar en subcarpetas");
            ui.add(
                egui::Label::new(format!("«{}» en {}", self.query, self.root.display())).truncate(),
            );
            if let Some(m) = &self.result {
                ui.label(format!(
                    "{} resultados · {} omitidos",
                    m.hits.len(),
                    m.skipped
                ));
                if m.capped {
                    ui.label("Límite alcanzado. Acota la búsqueda.");
                }
                ui.label("Elige un resultado para localizarlo en su carpeta.");
                egui::ScrollArea::vertical().max_height(235.).show_rows(
                    ui,
                    28.,
                    m.hits.len(),
                    |ui, range| {
                        for i in range {
                            let p = &m.hits[i];
                            let text = p
                                .strip_prefix(&self.root)
                                .unwrap_or(p)
                                .display()
                                .to_string();
                            if ui
                                .add_sized(
                                    [ui.available_width(), 28.],
                                    egui::Button::new(text).truncate(),
                                )
                                .on_hover_text(p.display().to_string())
                                .clicked()
                            {
                                choice = Some(p.clone());
                            }
                        }
                    },
                );
            } else {
                ui.spinner();
                ui.label("Buscando…");
            }
            if ui
                .button(if self.result.is_some() {
                    "Cerrar"
                } else {
                    "Cancelar"
                })
                .clicked()
            {
                self.closed = true
            }
        });
        self.closed |= response.should_close() || choice.is_some();
        choice
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_subtrees_skips_bin_and_stops() {
        let root = env::temp_dir().join(format!("oxide-search-{}", std::process::id()));
        let bin = root.join(ops::BIN);
        let d = root.join("fotos");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&d).unwrap();
        fs::create_dir(&bin).unwrap();
        for p in [&d, &bin] {
            fs::write(p.join("Árbol.png"), b"test").unwrap();
        }
        assert_eq!(
            collect(&root, "árB", &AtomicBool::new(false)).hits,
            vec![d.join("Árbol.png")]
        );
        assert!(
            collect(&root, "png", &AtomicBool::new(true))
                .hits
                .is_empty()
        );
        for p in [&d, &bin] {
            fs::remove_file(p.join("Árbol.png")).unwrap();
            fs::remove_dir(p).unwrap();
        }
        fs::remove_dir(root).unwrap();
    }
}
