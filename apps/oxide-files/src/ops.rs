use super::*;
use std::os::windows::{ffi::OsStrExt, fs::MetadataExt};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
pub const BIN: &str = ".Oxide-Papelera";

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Folder,
    File,
    Rename,
    Copy,
    Move,
    Trash,
    Restore,
}
impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::Folder => "Nueva carpeta",
            Self::File => "Nuevo archivo",
            Self::Rename => "Renombrar",
            Self::Copy => "Copiar a…",
            Self::Move => "Mover a…",
            Self::Trash => "Enviar a papelera de Oxide",
            Self::Restore => "Restaurar",
        }
    }
}
pub struct Request {
    kind: Kind,
    src: PathBuf,
    dest: PathBuf,
    name: String,
}
fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg)
}
fn check_name(name: &str) -> io::Result<()> {
    let stem = name.split('.').next().unwrap_or("").trim().to_uppercase();
    let port = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"));
    if name.is_empty()
        || name.ends_with([' ', '.'])
        || name
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
        || matches!(
            stem.as_str(),
            "NUL" | "CON" | "PRN" | "AUX" | "CONIN$" | "CONOUT$"
        )
        || port.is_some_and(|s| {
            s.chars().count() == 1 && s.chars().all(|c| "0123456789¹²³".contains(c))
        })
        || name.eq_ignore_ascii_case(std::ffi::OsStr::new(BIN))
    {
        return Err(invalid(
            "Elige un nombre válido sin rutas ni nombres reservados.",
        ));
    }
    Ok(())
}
fn real(p: &Path) -> io::Result<fs::Metadata> {
    let meta = fs::symlink_metadata(p)?;
    if meta.file_attributes() & 0x400 != 0 {
        return Err(invalid(
            "La operación no admite enlaces ni puntos de reanálisis.",
        ));
    }
    Ok(meta)
}
fn wide(p: &Path) -> io::Result<Vec<u16>> {
    let mut v: Vec<_> = p.as_os_str().encode_wide().collect();
    if v.contains(&0) {
        return Err(invalid("Ruta no válida"));
    }
    v.push(0);
    Ok(v)
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn MoveFileExW(src: *const u16, dst: *const u16, flags: u32) -> i32;
    fn CopyFileW(src: *const u16, dst: *const u16, fail_if_exists: i32) -> i32;
}
fn transfer(src: &Path, dst: &Path, copy: bool) -> io::Result<()> {
    let from = wide(src)?;
    let to = wide(dst)?;
    // Both buffers are NUL-terminated and remain alive during these synchronous calls.
    // Zero flags disallow replacement and cross-volume moves. Copy also refuses collisions.
    let ok = unsafe {
        if copy {
            CopyFileW(from.as_ptr(), to.as_ptr(), 1)
        } else {
            MoveFileExW(from.as_ptr(), to.as_ptr(), 0)
        }
    };
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
fn guard(stop: &AtomicBool) -> io::Result<()> {
    if stop.load(Ordering::Relaxed) {
        Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Copia cancelada",
        ))
    } else {
        Ok(())
    }
}
fn copy_tree(src: &Path, dest: &Path, stop: &AtomicBool) -> io::Result<()> {
    guard(stop)?;
    if real(src)?.is_file() {
        return transfer(src, dest, true);
    }
    fs::create_dir(dest)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        copy_tree(&entry.path(), &dest.join(entry.file_name()), stop)?;
    }
    Ok(())
}
impl Request {
    pub fn new(kind: Kind, src: PathBuf) -> Self {
        let name = if kind == Kind::Rename {
            src.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        } else {
            String::new()
        };
        Self {
            kind,
            src,
            name,
            dest: PathBuf::new(),
        }
    }
    fn target(&self) -> io::Result<PathBuf> {
        use Kind::*;
        if matches!(self.kind, File | Folder | Rename) {
            check_name(&self.name)?;
        }
        if matches!(self.kind, File | Folder) {
            return Ok(self.src.join(&self.name));
        }
        let parent = self
            .src
            .parent()
            .ok_or_else(|| invalid("Sin carpeta contenedora"))?;
        let file = self
            .src
            .file_name()
            .ok_or_else(|| invalid("Falta el nombre"))?;
        if file.eq_ignore_ascii_case(std::ffi::OsStr::new(BIN)) {
            return Err(invalid("Carpeta de recuperación reservada"));
        }
        Ok(match self.kind {
            Rename => parent.join(&self.name),
            Trash => parent.join(BIN).join(file),
            Restore => {
                if !in_bin(parent) {
                    return Err(invalid("Fuera de la papelera"));
                }
                parent
                    .parent()
                    .ok_or_else(|| invalid("Sin carpeta original"))?
                    .join(file)
            }
            Move | Copy => {
                if !self.dest.is_absolute() {
                    return Err(invalid("Elige una carpeta de destino"));
                }
                self.dest.join(file)
            }
            _ => unreachable!(),
        })
    }
    fn apply(&self, stop: &AtomicBool) -> io::Result<()> {
        use Kind::*;
        guard(stop)?;
        let target = self.target()?;
        let meta = real(&self.src)?;
        match self.kind {
            Folder => fs::create_dir(target),
            File => fs::File::create_new(target).map(drop),
            _ => {
                if self.kind == Trash {
                    let bin = target.parent().unwrap();
                    match fs::create_dir(bin) {
                        Ok(()) => {}
                        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                        Err(e) => return Err(e),
                    }
                }
                let parent = target.parent().unwrap();
                if !real(parent)?.is_dir() {
                    return Err(invalid("Destino no válido"));
                }
                if self.kind == Copy {
                    if meta.is_dir() {
                        let a = fs::canonicalize(&self.src)?
                            .to_string_lossy()
                            .to_lowercase();
                        let b = fs::canonicalize(parent)?.to_string_lossy().to_lowercase();
                        if Path::new(&b).starts_with(Path::new(&a)) {
                            return Err(invalid(
                                "No se puede copiar una carpeta dentro de sí misma",
                            ));
                        }
                    }
                    copy_tree(&self.src, &target, stop)
                } else {
                    transfer(&self.src, &target, false)
                }
            }
        }
    }
}
pub fn in_bin(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|s| s.eq_ignore_ascii_case(std::ffi::OsStr::new(BIN)))
}

#[derive(Default)]
pub struct Manager {
    pub draft: Option<Request>,
    job: Option<(mpsc::Receiver<io::Result<()>>, Arc<AtomicBool>, bool)>,
    pub message: String,
}
impl Manager {
    pub fn active(&self) -> bool {
        self.job.is_some() || self.draft.is_some()
    }
    pub fn show(&mut self, ctx: &Context) -> bool {
        use Kind::*;
        if let Some((rx, stop, copy)) = &self.job {
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {
                    egui::Modal::new("work".into()).show(ctx, |ui| {
                        ui.spinner();
                        ui.label("Operación en curso…");
                        if *copy && ui.button("Detener tras el archivo actual").clicked() {
                            stop.store(true, Ordering::Relaxed)
                        }
                    });
                    return false;
                }
                result => {
                    self.message = match result {
                        Ok(Ok(())) => "Operación completada".into(),
                        Ok(Err(e)) => format!(
                            "{e}{}",
                            if *copy {
                                " · La copia puede estar incompleta. Se conserva el original."
                            } else {
                                ""
                            }
                        ),
                        Err(_) => "Operación interrumpida. Revisa el destino.".into(),
                    };
                    self.job = None;
                    return true;
                }
            }
        }
        if let Some(req) = &mut self.draft {
            let mut apply = false;
            let mut cancel = false;
            let response=egui::Modal::new("confirm".into()).show(ctx,|ui|{
 ui.set_width(420.);
 ui.heading(req.kind.title());
 ui.label(req.src.display().to_string());
 if matches!(req.kind,Folder|File|Rename){ui.label("Nombre");ui.text_edit_singleline(&mut req.name);}
 if matches!(req.kind,Copy|Move)&&ui.button("Elegir destino").clicked(){
 if let Some(p)=rfd::FileDialog::new().pick_folder(){req.dest=p}
 }
 if req.kind==Trash{ui.label("Se moverá a .Oxide-Papelera dentro de esta carpeta. Puedes restaurarlo desde allí.");}
 let target=req.target();
 match &target{Ok(path)=>{ui.label(format!("Destino · {}",path.display()));},Err(e)=>{ui.label(e.to_string());}}
 ui.label("Los elementos existentes no se reemplazan.");
 ui.horizontal(|ui|{
 cancel=ui.button("Cancelar").clicked();
 apply=ui.add_enabled(target.is_ok(),egui::Button::new("Confirmar")).clicked();
 });
 });
            if cancel || response.should_close() {
                self.draft = None
            } else if apply {
                let req = self.draft.take().unwrap();
                let stop = Arc::new(AtomicBool::new(false));
                let (tx, rx) = mpsc::channel();
                self.job = Some((rx, stop.clone(), req.kind == Copy));
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(req.apply(&stop));
                    ctx.request_repaint();
                });
            }
        }
        false
    }
}
pub fn toolbar(ui: &mut egui::Ui, here: &Path, selection: Option<&Path>) -> Option<Request> {
    use Kind::*;
    let mut chosen = None;
    if in_bin(here) {
        if let Some(src) = selection {
            if ui.button("Restaurar").clicked() {
                chosen = Some(Request::new(Restore, src.into()))
            }
        }
    } else {
        ui.menu_button("Nuevo", |ui| {
            for k in [Folder, File] {
                if ui.button(k.title()).clicked() {
                    chosen = Some(Request::new(k, here.into()));
                    ui.close();
                }
            }
        });
        if let Some(src) = selection.filter(|p| !in_bin(p)) {
            ui.menu_button("Acciones", |ui| {
                for k in [Copy, Move, Rename, Trash] {
                    if ui.button(k.title()).clicked() {
                        chosen = Some(Request::new(k, src.into()));
                        ui.close();
                    }
                }
            });
        }
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use Kind::*;
    #[test]
    fn rejects_paths_and_devices() {
        for name in [
            "", "..", "../x", "C:\\file", "CON.txt", "COM1", "a:stream", "nul ", "a.", BIN,
            "/folder",
        ] {
            assert!(check_name(name).is_err(), "{name}")
        }
        assert!(check_name("Mi foto número 01.png").is_ok());
    }
    #[test]
    fn lifecycle_no_overwrite_and_cancellation() {
        let dir = env::temp_dir().join(format!("oxide-ops-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let run = |kind, src: &Path, name: &str, dest: &Path| {
            Request {
                kind,
                src: src.into(),
                name: name.into(),
                dest: dest.into(),
            }
            .apply(&AtomicBool::new(false))
        };
        run(Folder, &dir, "Destino", &dir).unwrap();
        run(File, &dir, "nota.txt", &dir).unwrap();
        let note = dir.join("nota.txt");
        let dest = dir.join("Destino");
        let copy = dest.join("nota.txt");
        fs::write(&note, "hola").unwrap();
        assert!(run(File, &dir, "nota.txt", &dir).is_err());
        let canceled = Request {
            kind: Copy,
            src: note.clone(),
            name: String::new(),
            dest: dest.clone(),
        };
        assert!(canceled.apply(&AtomicBool::new(true)).is_err());
        assert!(!copy.exists());
        run(Copy, &note, "", &dest).unwrap();
        assert_eq!(fs::read(&copy).unwrap(), b"hola");
        fs::write(&copy, "otra").unwrap();
        assert!(run(Copy, &note, "", &dest).is_err());
        assert!(run(Move, &note, "", &dest).is_err());
        assert_eq!(fs::read(&copy).unwrap(), b"otra");
        assert_eq!(fs::read(&note).unwrap(), b"hola");
        run(Rename, &note, "renombrada.txt", &dir).unwrap();
        let renamed = dir.join("renombrada.txt");
        run(Move, &renamed, "", &dest).unwrap();
        let file = dest.join("renombrada.txt");
        let bin = dest.join(BIN);
        let saved = bin.join("renombrada.txt");
        run(Trash, &file, "", &dir).unwrap();
        assert!(!file.exists());
        assert_eq!(fs::read(&saved).unwrap(), b"hola");
        fs::write(&file, "nuevo").unwrap();
        assert!(run(Restore, &saved, "", &dir).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"nuevo");
        fs::remove_file(&file).unwrap();
        run(Restore, &saved, "", &dir).unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"hola");
        assert!(run(Copy, &dest, "", &dest).is_err());
        fs::remove_file(file).unwrap();
        fs::remove_file(copy).unwrap();
        fs::remove_dir(bin).unwrap();
        fs::remove_dir(dest).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
