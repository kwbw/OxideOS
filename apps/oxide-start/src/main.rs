#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod bar;
mod diagnostic;
use egui::{Color32, Context, RichText, vec2};
use oxide_ui::*;
use std::{
    path::{Path, PathBuf},
    process::Command,
};
struct Tile {
    title: &'static str,
    description: &'static str,
    app: &'static str,
    arg: Option<&'static str>,
}
const TILES: &[Tile] = &[
    Tile {
        title: "Oxide Files",
        description: "Carpetas y archivos",
        app: "oxide-files.exe",
        arg: None,
    },
    Tile {
        title: "Oxide Photos",
        description: "Fotos y exportación",
        app: "oxide-photos.exe",
        arg: None,
    },
    Tile {
        title: "Oxide Monitor",
        description: "CPU, memoria y procesos",
        app: "oxide-monitor.exe",
        arg: None,
    },
    Tile {
        title: "Muestras",
        description: "Archivos de prueba",
        app: "oxide-files.exe",
        arg: Some("Muestras"),
    },
    Tile {
        title: "Horizonte",
        description: "Abrir foto horizontal",
        app: "oxide-photos.exe",
        arg: Some("Muestras/01 - Horizonte.png"),
    },
    Tile {
        title: "Vertical",
        description: "Abrir foto vertical",
        app: "oxide-photos.exe",
        arg: Some("Muestras/02 - Vertical.png"),
    },
    Tile {
        title: "Oxide Writer",
        description: "Documentos DOCX",
        app: "oxide-writer.exe",
        arg: None,
    },
    Tile {
        title: "Oxide Browser",
        description: "Web y favoritos",
        app: "oxide-browser.exe",
        arg: None,
    },
];
fn command(root: &Path, tile: &Tile) -> Result<Command, String> {
    let exe = root.join(tile.app);
    if !exe.is_file() {
        return Err(format!("Falta {}. Extrae el ZIP completo.", tile.app));
    }
    let mut cmd = Command::new(exe);
    cmd.current_dir(root);
    if let Some(arg) = tile.arg {
        let path = root.join(arg);
        if !path.exists() {
            return Err(format!("Falta {arg}"));
        }
        cmd.arg(path);
    }
    Ok(cmd)
}
fn search_terms(t: &Tile) -> &'static str {
    if t.arg.is_some() {
        return "";
    }
    match t.app {
        "oxide-files.exe" => "explorador directorios explorer",
        "oxide-photos.exe" => "visor fotos imágenes imagen png jpg",
        "oxide-writer.exe" => "editor escribir texto word procesador",
        "oxide-browser.exe" => "navegador internet buscar web",
        "oxide-monitor.exe" => "administrador tareas rendimiento ram",
        _ => "",
    }
}

fn normalize(q: &str) -> String {
    q.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            _ => c,
        })
        .collect()
}
fn matches(q: &str) -> Vec<usize> {
    let q = normalize(q);
    [0, 1, 6, 7, 2, 3, 4, 5]
        .into_iter()
        .filter(|&i| {
            let t = &TILES[i];
            let text = normalize(&format!(
                "{} {} {}",
                t.title,
                t.description,
                search_terms(t)
            ));
            q.split_whitespace().all(|word| text.contains(word))
        })
        .collect()
}
struct Start {
    root: PathBuf,
    query: String,
    error: String,
    first: bool,
    settings: Option<Preferences>,
    info: diagnostic::Info,
}
impl Start {
    fn draw(&mut self, ctx: &Context) -> Option<usize> {
        let mut launch = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette(ctx).base).inner_margin(22))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Oxide")
                            .strong()
                            .size(26.)
                            .color(palette(ctx).accent),
                    );
                    ui.heading("Inicio");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Barra de tareas").clicked() {
                            if let Err(e) = Command::new(self.root.join("oxide-start.exe"))
                                .arg("--bar")
                                .spawn()
                            {
                                self.error = e.to_string()
                            }
                        }
                        if ui.button("Ajustes").clicked() {
                            self.settings = Some(Preferences::load())
                        }
                        if ui
                            .button("Estado")
                            .on_hover_text("Verificar paquete")
                            .clicked()
                        {
                            self.info.start(ctx, &self.root);
                        }
                        if ui.available_width() > 125. {
                            ui.label(RichText::new("Edición portátil").color(palette(ctx).muted));
                        }
                    });
                });
                ui.add_space(8.);
                let response = ui.add_sized(
                    [ui.available_width(), 38.],
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Buscar aplicaciones y muestras"),
                );
                if self.first {
                    response.request_focus();
                    self.first = false
                }
                let ids = matches(&self.query);
                if response.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                    launch = ids.first().copied();
                    response.request_focus();
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.query.clear();
                    self.error.clear();
                    response.request_focus();
                }
                ui.add_space(6.);
                if ids.is_empty() {
                    ui.label("Sin coincidencias. Pulsa Esc para volver.");
                }
                if !self.error.is_empty() {
                    ui.colored_label(palette(ctx).danger, &self.error);
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let cols = if ui.available_width() >= 720. {
                        4
                    } else if ui.available_width() < 545. {
                        2
                    } else {
                        3
                    };
                    for row in ids.chunks(cols) {
                        ui.columns(cols, |cols| {
                            for (ui, &i) in cols.iter_mut().zip(row) {
                                let t = &TILES[i];
                                let (rect, r) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), 132.),
                                    egui::Sense::click(),
                                );
                                let p = ui.painter();
                                p.rect_filled(
                                    rect,
                                    14,
                                    if r.hovered() || r.has_focus() {
                                        palette(ctx).active
                                    } else {
                                        palette(ctx).card
                                    },
                                );
                                let c = rect.center_top() + vec2(0., 42.);
                                match i {
                                    0 | 3 => folder(ui, c, 42.),
                                    2 => {
                                        p.rect_filled(
                                            egui::Rect::from_center_size(c, vec2(48., 36.)),
                                            8,
                                            BLUE,
                                        );
                                        let points = [
                                            (-18., 3.),
                                            (-10., 3.),
                                            (-5., -9.),
                                            (2., 11.),
                                            (8., -3.),
                                            (12., 3.),
                                            (18., 3.),
                                        ]
                                        .map(|(x, y)| c + vec2(x, y));
                                        p.add(egui::Shape::line(
                                            points.to_vec(),
                                            (2., Color32::WHITE),
                                        ));
                                    }
                                    6 => {
                                        p.rect_filled(
                                            egui::Rect::from_center_size(c, vec2(34., 42.)),
                                            5,
                                            Color32::from_rgb(27, 87, 192),
                                        );
                                        for y in [-9., -3., 3., 9.] {
                                            p.line_segment(
                                                [
                                                    c + vec2(-10., y),
                                                    c + vec2(if y == 9. { 3. } else { 10. }, y),
                                                ],
                                                (2., Color32::WHITE),
                                            );
                                        }
                                    }
                                    7 => {
                                        p.circle_filled(c, 20., Color32::from_rgb(0, 140, 143));
                                        p.circle_stroke(c, 14., (1.5, Color32::WHITE));
                                        p.line_segment(
                                            [c - vec2(14., 0.), c + vec2(14., 0.)],
                                            (1.5, Color32::WHITE),
                                        );
                                        p.add(egui::epaint::EllipseShape::stroke(
                                            c,
                                            vec2(6., 14.),
                                            (1.5, Color32::WHITE),
                                        ));
                                    }
                                    _ => photo_mark(ui, c, 40.),
                                }
                                for (text, y, size, col) in [
                                    (t.title, 83., 16., palette(ctx).text),
                                    (t.description, 106., 12., palette(ctx).muted),
                                ] {
                                    p.text(
                                        rect.center_top() + vec2(0., y),
                                        egui::Align2::CENTER_CENTER,
                                        text,
                                        egui::FontId::proportional(size),
                                        col,
                                    );
                                }
                                if r.clicked() {
                                    launch = Some(i)
                                }
                                r.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::WidgetType::Button,
                                        true,
                                        t.title,
                                    )
                                });
                                r.on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(t.description);
                            }
                        });
                        ui.add_space(9.);
                    }
                });
            });
        if self.info.show(ctx) {
            launch = None;
        }
        if let Some(mut pref) = self.settings {
            launch = None;
            let mut apply = false;
            let mut cancel = false;
            let dialog = egui::Modal::new("preferences".into()).show(ctx, |ui| {
                ui.set_width(358.);
                ui.heading("Ajustes de OxideOS");
                ui.label("Tema");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut pref.dark, false, "Claro");
                    ui.selectable_value(&mut pref.dark, true, "Oscuro");
                });
                ui.label("Escala de las aplicaciones");
                ui.horizontal(|ui| {
                    for n in [90, 100, 110, 125] {
                        ui.selectable_value(&mut pref.zoom, n, format!("{n} %"));
                    }
                });
                ui.add_space(8.);
                ui.label("Actualización de Monitor y de la barra");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut pref.eco, false, "Normal · 1 s");
                    ui.selectable_value(&mut pref.eco, true, "Ahorro · 4 s");
                });
                ui.label("El cambio se aplica a Inicio y a las aplicaciones que abras después.");
                ui.horizontal(|ui| {
                    apply = primary(ui, "Guardar").clicked();
                    cancel = ui.button("Cancelar").clicked();
                    if ui.button("Restablecer").clicked() {
                        pref = Preferences::default();
                    }
                });
            });
            self.settings = Some(pref);
            if cancel || dialog.should_close() {
                self.settings = None
            } else if apply {
                match pref.save() {
                    Ok(()) => {
                        pref.apply(ctx);
                        self.settings = None;
                        self.error.clear();
                    }
                    Err(e) => {
                        self.error = e.to_string();
                        self.settings = None;
                    }
                }
            }
        }
        launch
    }
}
impl eframe::App for Start {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let chosen = self.draw(ctx);
        let probe = vm_frame(ctx, "start", true);
        if let Some(i) = chosen.or(probe.then_some(3)) {
            self.error = command(&self.root, &TILES[i])
                .and_then(|mut cmd| cmd.spawn().map(|_| ()).map_err(|e| e.to_string()))
                .err()
                .unwrap_or_default();
        }
    }
}
fn main() -> eframe::Result {
    let exe = std::env::current_exe().expect("Ubicación del lanzador");
    let root = exe.parent().unwrap().to_owned();
    if std::env::args_os().nth(1).is_some_and(|a| a == "--verify") {
        if diagnostic::check(&root).is_err() {
            std::process::exit(3);
        }
        return Ok(());
    }
    if std::env::args_os().nth(1).is_some_and(|a| a == "--bar") {
        return bar::run(root);
    }
    if std::env::args_os()
        .nth(1)
        .is_some_and(|a| a == "--check-package")
    {
        if TILES.iter().any(|t| command(&root, t).is_err()) {
            std::process::exit(2)
        }
        return Ok(());
    }
    eframe::run_native(
        "Oxide Inicio",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([830., 510.])
                .with_min_inner_size([630., 460.]),
            ..Default::default()
        },
        Box::new(|cc| {
            fluent(&cc.egui_ctx);
            Ok(Box::new(Start {
                root,
                query: String::new(),
                error: String::new(),
                first: true,
                settings: None,
                info: Default::default(),
            }))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_and_ui() {
        assert_eq!(matches(" CPU "), vec![2]);
        assert_eq!(matches("IMAGENES"), vec![1]);
        assert_eq!(matches("navegador"), vec![7]);
        assert_eq!(matches("texto docx"), vec![6]);
        assert_eq!(matches("explorador"), vec![0]);
        assert_eq!(matches("").len(), TILES.len());
        assert!(matches("xyzzy").is_empty());
        let ctx = Context::default();
        fluent(&ctx);
        let mut start = Start {
            root: PathBuf::new(),
            query: String::new(),
            error: String::new(),
            first: true,
            settings: None,
            info: Default::default(),
        };
        let out = ctx.run(Default::default(), |ctx| {
            assert!(start.draw(ctx).is_none());
        });
        assert!(!out.shapes.is_empty());
    }
    #[test]
    fn launcher_routes_without_shell() {
        let root = std::env::temp_dir().join(format!("oxide start {}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        assert!(command(&root, &TILES[3]).is_err());
        let exe = root.join(TILES[3].app);
        std::fs::write(&exe, []).unwrap();
        let dir = root.join("Muestras");
        std::fs::create_dir(&dir).unwrap();
        let cmd = command(&root, &TILES[3]).unwrap();
        assert_eq!(cmd.get_program(), exe.as_os_str());
        assert_eq!(cmd.get_args().next().unwrap(), dir.as_os_str());
        std::fs::remove_file(exe).unwrap();
        std::fs::remove_dir(dir).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
