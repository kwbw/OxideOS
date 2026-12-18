use egui::{Context, RichText};
use oxide_ui::palette;
use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::Path, sync::mpsc};

const APPS: [&str; 6] = [
    "oxide-start.exe",
    "oxide-files.exe",
    "oxide-photos.exe",
    "oxide-writer.exe",
    "oxide-browser.exe",
    "oxide-monitor.exe",
];
fn checksum(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let mut buf = [0; 32768];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect())
}
pub fn check(root: &Path) -> Result<String, String> {
    let manifest = root.join("PACKAGE.sha256");
    let list = fs::read_to_string(&manifest)
        .map_err(|_| "Falta PACKAGE.sha256. Extrae el paquete completo.".to_owned())?;
    let version =
        fs::read_to_string(root.join("VERSION.txt")).map_err(|_| "Falta VERSION.txt".to_owned())?;
    let id = version.trim();
    if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Versión no reconocida".into());
    }
    for name in APPS
        .into_iter()
        .chain(["VERSION.txt", "PRUEBA-VM.md", "SHA256SUMS.txt"])
    {
        let sum = checksum(&root.join(name)).map_err(|e| format!("{name} · {e}"))?;
        let row = format!("{sum}  {name}");
        if !list.lines().any(|s| s == row) {
            return Err(format!("Integridad incorrecta · {name}"));
        }
    }
    Ok(format!(
        "6 aplicaciones verificadas · {}\nSHA-256 del manifiesto\n{}",
        &id[..10],
        checksum(&manifest)?
    ))
}

#[derive(Default)]
pub struct Info {
    open: bool,
    rx: Option<mpsc::Receiver<Result<String, String>>>,
    result: Option<Result<String, String>>,
}
impl Info {
    pub fn start(&mut self, ctx: &Context, root: &Path) {
        self.open = true;
        if self.rx.is_some() {
            return;
        }
        let root = root.to_owned();
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.result = None;
        std::thread::spawn(move || {
            let _ = tx.send(check(&root));
            ctx.request_repaint();
        });
    }
    pub fn show(&mut self, ctx: &Context) -> bool {
        if !self.open {
            return false;
        }
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(r) => {
                    self.result = Some(r);
                    self.rx = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.result = Some(Err("Comprobación interrumpida".into()));
                    self.rx = None;
                }
                _ => {}
            }
        }
        let mut close = false;
        let dialog=egui::Modal::new("integrity".into()).show(ctx,|ui|{
            ui.set_width(390.);
            ui.heading("Estado del paquete");
            ui.add_space(6.);
            match &self.result {
                None=>{ui.spinner();ui.label("Comprobando ejecutables…");}
                Some(Ok(text))=>{
                    ui.label(RichText::new(text).color(palette(ctx).positive));
                    if ui.button("Copiar SHA-256").clicked(){ctx.copy_text(text.lines().last().unwrap_or_default().into());}
                }
                Some(Err(err))=>{ui.colored_label(palette(ctx).danger,err);}
            }
            ui.add_space(6.);
            ui.label("Compara el SHA-256 con el resumen de GitHub Actions. Esta comprobación local no acredita la identidad del editor. Las muestras se pueden modificar.");
            close=ui.button("Cerrar").clicked();
        });
        self.open = !(close || dialog.should_close());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_tampered_application() {
        let root = std::env::temp_dir().join(format!("package-diagnostic-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut list = String::new();
        for name in APPS
            .into_iter()
            .chain(["VERSION.txt", "PRUEBA-VM.md", "SHA256SUMS.txt"])
        {
            let path = root.join(name);
            fs::write(&path, "a".repeat(40)).unwrap();
            list.push_str(&format!("{}  {name}\n", checksum(&path).unwrap()));
        }
        fs::write(root.join("PACKAGE.sha256"), list).unwrap();
        assert!(check(&root).is_ok());
        fs::write(root.join(APPS[1]), "modified").unwrap();
        assert!(check(&root).unwrap_err().contains(APPS[1]));
        fs::remove_dir_all(root).unwrap();
    }
}
