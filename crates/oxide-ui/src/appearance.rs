use super::*;
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Preferences {
    pub dark: bool,
    pub zoom: u16,
    pub eco: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            dark: false,
            zoom: 100,
            eco: false,
        }
    }
}
impl Preferences {
    pub fn refresh(self) -> std::time::Duration {
        std::time::Duration::from_secs(if self.eco { 4 } else { 1 })
    }
    fn parse(raw: &str) -> Option<Self> {
        let (mode, z) = raw.trim().split_once(' ')?;
        let dark = match mode {
            "light" => false,
            "dark" => true,
            _ => return None,
        };
        let (z, eco) = match z.split_once(' ') {
            Some((z, "eco")) => (z, true),
            Some((z, "normal")) => (z, false),
            None => (z, false),
            _ => return None,
        };
        let zoom = z.parse().ok()?;
        [90, 100, 110, 125]
            .contains(&zoom)
            .then_some(Self { dark, zoom, eco })
    }
    fn path() -> io::Result<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join("OxideOS").join("appearance-v1.txt"))
            .ok_or_else(|| io::Error::other("LOCALAPPDATA no disponible"))
    }
    pub fn load() -> Self {
        #[cfg(feature = "vm-check")]
        if std::env::var("OXIDE_VM_CHECK").as_deref() == Ok("1") {
            return Self::parse(&std::env::var("OXIDE_VM_STYLE").unwrap_or_default())
                .unwrap_or_default();
        }
        Self::path()
            .ok()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| Self::parse(&raw))
            .unwrap_or_default()
    }
    fn write(self, file: &Path) -> io::Result<()> {
        let dir = file.parent().ok_or_else(|| io::Error::other("Sin ruta"))?;
        std::fs::create_dir_all(dir)?;
        let temp = dir.join(format!("preferences-{}.tmp", std::process::id()));
        let mut f = std::fs::File::create_new(&temp)?;
        let result = (|| {
            writeln!(
                f,
                "{} {} {}",
                if self.dark { "dark" } else { "light" },
                self.zoom,
                if self.eco { "eco" } else { "normal" }
            )?;
            f.sync_all()?;
            drop(f);
            std::fs::rename(&temp, file)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result
    }
    pub fn save(self) -> io::Result<()> {
        self.write(&Self::path()?)
    }
    pub fn apply(self, ctx: &Context) {
        ctx.set_theme(if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        ctx.set_zoom_factor(self.zoom as f32 / 100.);
        super::style(ctx, self.dark);
    }
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub text: Color32,
    pub muted: Color32,
    pub base: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub active: Color32,
    pub accent: Color32,
    pub danger: Color32,
    pub positive: Color32,
}
pub fn palette(ctx: &Context) -> Palette {
    colors(ctx.style().visuals.dark_mode)
}
pub(super) fn colors(dark: bool) -> Palette {
    let rgb = Color32::from_rgb;
    if dark {
        Palette {
            text: rgb(238, 244, 253),
            muted: rgb(181, 201, 227),
            base: rgb(19, 28, 42),
            panel: rgb(33, 46, 65),
            card: rgb(26, 37, 53),
            active: rgb(43, 80, 119),
            accent: rgb(119, 193, 255),
            danger: rgb(255, 155, 151),
            positive: rgb(88, 219, 197),
        }
    } else {
        Palette {
            text: INK,
            muted: MUTED,
            base: CANVAS,
            panel: SURFACE,
            card: Color32::WHITE,
            active: rgb(209, 232, 255),
            accent: BLUE,
            danger: rgb(154, 55, 39),
            positive: rgb(0, 130, 115),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_roundtrip() {
        let root = std::env::temp_dir().join(format!("oxide-pref-{}", std::process::id()));
        let path = root.join("settings.txt");
        for dark in [true, false] {
            let value = Preferences {
                dark,
                zoom: 125,
                eco: dark,
            };
            value.write(&path).unwrap();
            assert_eq!(
                Preferences::parse(&std::fs::read_to_string(&path).unwrap()),
                Some(value)
            );
        }
        assert_eq!(
            Preferences::parse("light 100"),
            Some(Preferences::default())
        );
        assert!(Preferences::parse("dark 100 turbo").is_none());
        assert!(Preferences::parse("dark 999").is_none());
        assert!(Preferences::parse("blue 100").is_none());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
