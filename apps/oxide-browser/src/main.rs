#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use egui::{Context, Key, RichText};
use oxide_ui::*;
use std::{
    cell::RefCell,
    fs,
    io::Write,
    path::{Path, PathBuf},
    rc::Rc,
};
use url::Url;
use wry::{
    NewWindowResponse, Rect, WebContext, WebView, WebViewBuilder,
    dpi::{PhysicalPosition, PhysicalSize},
};

fn address(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s.len() > 4096 || s.chars().any(char::is_control) {
        return None;
    }
    let url = if s.contains("://") {
        Url::parse(s).ok()?
    } else if s.contains(':')
        && !s
            .split_once(':')?
            .1
            .split('/')
            .next()?
            .parse::<u16>()
            .is_ok()
    {
        return None;
    } else if !s.contains(' ') && (s.contains('.') || s.starts_with("localhost")) {
        Url::parse(&format!("https://{s}")).ok()?
    } else {
        let mut u = Url::parse("https://duckduckgo.com/").ok()?;
        u.query_pairs_mut().append_pair("q", s);
        u
    };
    if matches!(url.scheme(), "http" | "https")
        && url.host().is_some()
        && url.username().is_empty()
        && url.password().is_none()
    {
        Some(url.into())
    } else {
        None
    }
}
fn web(s: &str) -> bool {
    (s.starts_with("https://") || s.starts_with("http://")) && address(s).is_some()
}
fn read_links(file: &Path) -> Vec<String> {
    fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .filter(|s| web(s))
        .take(500)
        .map(str::to_owned)
        .collect()
}
fn toggle(file: &Path, links: &mut Vec<String>, url: &str) -> std::io::Result<()> {
    if !web(url) {
        return Err(std::io::Error::other("Dirección no admitida"));
    }
    let mut next = links.clone();
    if let Some(i) = next.iter().position(|s| s == url) {
        next.remove(i);
    } else if next.len() < 500 {
        next.push(url.into())
    } else {
        return Err(std::io::Error::other("Máximo de 500 favoritos"));
    }
    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create_new(&tmp)?;
    f.write_all(next.join("\n").as_bytes())?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, file)?;
    *links = next;
    Ok(())
}
#[derive(Default)]
struct State {
    title: String,
    location: String,
    pending: Option<String>,
    approved: Option<(String, PathBuf)>,
    notice: String,
    done: bool,
}
struct Tab {
    home: bool,
    view: WebView,
    state: Rc<RefCell<State>>,
}
struct Browser {
    tabs: Vec<Tab>,
    active: usize,
    profile: WebContext,
    bookmarks: PathBuf,
    links: Vec<String>,
    input: String,
    query: String,
    editing: bool,
    list: bool,
    error: String,
    #[cfg(feature = "fixtures")]
    test: Option<fixture::Test>,
}
fn bounds(area: egui::Rect, scale: f32) -> Rect {
    Rect {
        position: PhysicalPosition::new(
            (area.left() * scale).round() as i32,
            (area.top() * scale).round() as i32,
        )
        .into(),
        size: PhysicalSize::new(
            (area.width() * scale).max(1.) as u32,
            (area.height() * scale).max(1.) as u32,
        )
        .into(),
    }
}
impl Browser {
    fn select(&mut self, i: usize) {
        if self.tabs.is_empty() {
            return;
        }
        self.active = i.min(self.tabs.len() - 1);
        for (k, t) in self.tabs.iter().enumerate() {
            let _ = t.view.set_visible(k == self.active && !t.home);
        }
        self.input = self.tabs[self.active].state.borrow().location.clone();
        self.editing = false;
        self.list = false;
    }
    fn add(&mut self, frame: &eframe::Frame, ctx: &Context, url: Option<String>) {
        if self.tabs.len() >= 16 {
            self.error = "Límite de 16 pestañas".into();
            return;
        }
        let state = Rc::new(RefCell::new(State::default()));
        let location = state.clone();
        let title = state.clone();
        let pending = state.clone();
        let completed = state.clone();
        let c = ctx.clone();
        let d = ctx.clone();
        let e = ctx.clone();
        let f = ctx.clone();
        let builder = WebViewBuilder::new_with_web_context(&mut self.profile)
            .with_bounds(bounds(
                egui::Rect::from_min_size(egui::pos2(0., 200.), egui::vec2(1., 1.)),
                1.,
            ))
            .with_navigation_handler(|s| s == "about:blank" || web(&s))
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_document_title_changed_handler(move |s| {
                title.borrow_mut().title = s.chars().take(100).collect();
                c.request_repaint()
            })
            .with_on_page_load_handler(move |_, s| {
                if web(&s) {
                    location.borrow_mut().location = s;
                }
                d.request_repaint()
            })
            .with_download_started_handler(move |s, path| {
                let mut p = pending.borrow_mut();
                if let Some((approved, dest)) = p.approved.take() {
                    if s == approved && !dest.exists() {
                        *path = dest;
                        p.notice = "Descargando…".into();
                        e.request_repaint();
                        return true;
                    }
                }
                if web(&s) {
                    p.pending = Some(s)
                } else {
                    p.notice = "Descarga no admitida".into()
                }
                e.request_repaint();
                false
            })
            .with_download_completed_handler(move |_, path, ok| {
                let mut st = completed.borrow_mut();
                if ok {
                    st.notice =
                        format!("Descarga guardada · {}", path.unwrap_or_default().display());
                    st.done = true;
                } else if st.pending.is_none() {
                    st.notice = "No se pudo completar la descarga".into()
                }
                f.request_repaint();
            });
        let url = url.filter(|s| web(s));
        let home = url.is_none();
        let builder = if let Some(url) = url {
            builder.with_url(url)
        } else {
            builder.with_visible(false)
        };
        match builder.build_as_child(frame) {
            Ok(view) => {
                self.tabs.push(Tab { view, state, home });
                self.select(self.tabs.len() - 1);
                self.error.clear();
            }
            Err(e) => self.error = format!("WebView2 no disponible · {e}"),
        }
    }
    fn go(&mut self, url: &str) {
        let Some(t) = self.tabs.get_mut(self.active) else {
            return;
        };
        if let Some(s) = address(url) {
            self.input = s.clone();
            self.editing = false;
            self.list = false;
            self.error.clear();
            if let Err(e) = t.view.load_url(&s) {
                self.error = e.to_string()
            } else if t.home {
                t.home = false;
                let _ = t.view.set_visible(true);
            }
        } else {
            self.error = "Usa una dirección HTTP o HTTPS válida".into()
        }
    }
    fn approve(&mut self, url: String, path: PathBuf) {
        if path.exists() {
            self.error = "No se reemplazan archivos existentes".into();
            return;
        }
        let tab = &self.tabs[self.active];
        {
            let mut st = tab.state.borrow_mut();
            st.pending = None;
            st.approved = Some((url.clone(), path));
        }
        if let Err(e) = tab.view.load_url(&url) {
            tab.state.borrow_mut().approved = None;
            self.error = e.to_string()
        }
    }
}
impl eframe::App for Browser {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        if self.tabs.is_empty() && self.error.is_empty() {
            self.add(frame, ctx, None)
        }
        let mut select = None;
        let mut close = None;
        let mut new = false;
        let mut dest = None;
        let mut download = None;
        egui::TopBottomPanel::top("chrome")
            .frame(bar(ctx))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (logo, _) =
                        ui.allocate_exact_size(egui::vec2(25., 25.), egui::Sense::hover());
                    glyph(ui, Glyph::Browser, logo.center(), 24.);
                    egui::ScrollArea::horizontal().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, t) in self.tabs.iter().enumerate() {
                                let s = t.state.borrow();
                                let label = if s.title.is_empty() {
                                    "Nueva pestaña".into()
                                } else {
                                    s.title.chars().take(22).collect::<String>()
                                };
                                ui.push_id(i, |ui| {
                                    if ui
                                        .selectable_label(i == self.active, label)
                                        .on_hover_text(&s.title)
                                        .clicked()
                                    {
                                        select = Some(i)
                                    }
                                    if self.tabs.len() > 1 && ui.small_button("×").clicked() {
                                        close = Some(i)
                                    }
                                });
                            }
                            new = action(ui, "+", "Nueva pestaña", true).clicked();
                        });
                    });
                });
                if let Some(t) = self.tabs.get(self.active) {
                    ui.horizontal(|ui| {
                        if action(ui, "←", "Atrás", true).clicked() {
                            let _ = t.view.go_back();
                        }
                        if action(ui, "→", "Adelante", true).clicked() {
                            let _ = t.view.go_forward();
                        }
                        if ui.button("Recargar").clicked() {
                            let _ = t.view.reload();
                        }
                        let current = t.state.borrow().location.clone();
                        if !self.editing {
                            self.input = current.clone()
                        }
                        let r = ui.add_sized(
                            [(ui.available_width() - 238.).max(120.), 32.],
                            egui::TextEdit::singleline(&mut self.input)
                                .hint_text("Dirección o búsqueda"),
                        );
                        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::L)) {
                            r.request_focus()
                        }
                        self.editing = r.has_focus();
                        if (r.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter)))
                            || ui.button("Ir").clicked()
                        {
                            dest = Some(self.input.clone())
                        }
                        if ui
                            .add_enabled(
                                web(&current),
                                egui::Button::new(if self.links.contains(&current) {
                                    "Quitar"
                                } else {
                                    "Guardar"
                                }),
                            )
                            .clicked()
                        {
                            if let Err(e) = toggle(&self.bookmarks, &mut self.links, &current) {
                                self.error = e.to_string()
                            }
                        }
                        if ui.selectable_label(self.list, "Favoritos").clicked() {
                            self.list = !self.list
                        }
                    });
                    if self.list {
                        egui::ScrollArea::vertical()
                            .max_height(140.)
                            .show(ui, |ui| {
                                if self.links.is_empty() {
                                    ui.label("Aún no hay favoritos");
                                }
                                for link in &self.links {
                                    if ui.link(link).clicked() {
                                        dest = Some(link.clone())
                                    }
                                }
                            });
                    }
                    let mut s = t.state.borrow_mut();
                    if let Some(url) = s.pending.clone() {
                        ui.horizontal(|ui| {
                            if ui.button("Guardar descarga").clicked() {
                                download = Some(url.clone())
                            }
                            if ui.button("Cancelar").clicked() {
                                s.pending = None
                            }
                            ui.add(egui::Label::new(&url).truncate())
                                .on_hover_text(&url);
                        });
                    } else if !s.notice.is_empty() {
                        ui.horizontal(|ui| {
                            if ui.button("Cerrar").clicked() {
                                s.notice.clear()
                            }
                            ui.add(egui::Label::new(&s.notice).truncate());
                        });
                    }
                }
                if !self.error.is_empty() {
                    ui.horizontal(|ui| {
                        if ui.button("Cerrar").clicked() {
                            self.error.clear()
                        }
                        ui.label(&self.error);
                    });
                }
            });
        if new {
            self.add(frame, ctx, None)
        }
        if let Some(i) = select {
            self.select(i)
        }
        if let Some(i) = close {
            self.tabs.remove(i);
            self.select(if i < self.active {
                self.active - 1
            } else {
                self.active
            });
        }
        if let Some(s) = dest.take() {
            self.go(&s)
        }
        if let Some(url) = download {
            if let Some(path) = rfd::FileDialog::new()
                .set_file_name("descarga.bin")
                .save_file()
            {
                self.approve(url, path)
            }
        }
        if let Some(t) = self.tabs.get(self.active) {
            if t.home {
                let p = palette(ctx);
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(p.base))
                    .show(ctx, |ui| {
                        ui.add_space((ui.available_height() * 0.5 - 106.).max(8.));
                        ui.vertical_centered(|ui| {
                            let (r, _) = ui
                                .allocate_exact_size(egui::Vec2::splat(82.), egui::Sense::hover());
                            glyph(ui, Glyph::Browser, r.center(), 82.);
                            ui.label(
                                RichText::new("Oxide Browser")
                                    .size(30.)
                                    .strong()
                                    .color(p.text),
                            );
                            let search = ui.add_sized(
                                [ui.available_width().min(490.), 40.],
                                egui::TextEdit::singleline(&mut self.query)
                                    .hint_text("Buscar en la web o escribir una dirección"),
                            );
                            if search.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter)) {
                                dest = Some(std::mem::take(&mut self.query));
                            }
                            if primary(ui, "Ver favoritos").clicked() {
                                self.list = true;
                            }
                        });
                    });
            } else {
                let _ = t
                    .view
                    .set_bounds(bounds(ctx.available_rect(), ctx.pixels_per_point()));
            }
        }
        if let Some(s) = dest {
            self.go(&s);
        }
        #[cfg(feature = "fixtures")]
        if let Some(mut test) = self.test.take() {
            test.step(self, ctx, frame);
            self.test = Some(test)
        }
    }
}
#[cfg(feature = "fixtures")]
mod fixture;
fn main() -> eframe::Result {
    let mut root = PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA"))
        .join("OxideOS/Browser");
    #[cfg(feature = "fixtures")]
    let test = fixture::Test::init(&mut root);
    fs::create_dir_all(&root).expect("Perfil");
    let bookmarks = root.join("favoritos.txt");
    let links = read_links(&bookmarks);
    let profile = WebContext::new(Some(root.join("WebView2")));
    eframe::run_native(
        "Oxide Browser",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_icon(app_icon(Glyph::Browser))
                .with_inner_size([910., 605.])
                .with_position([35., 22.])
                .with_min_inner_size([820., 460.]),
            ..Default::default()
        },
        Box::new(move |cc| {
            fluent(&cc.egui_ctx);
            Ok(Box::new(Browser {
                tabs: vec![],
                active: 0,
                profile,
                bookmarks,
                links,
                input: String::new(),
                query: String::new(),
                editing: false,
                list: false,
                error: String::new(),
                #[cfg(feature = "fixtures")]
                test,
            }))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses() {
        assert_eq!(address("ejemplo.com").unwrap(), "https://ejemplo.com/");
        for invalid in [
            "javascript:alert(1)",
            "file:///C:/",
            "data:text/html,hello",
            "https://user:password@site.com",
        ] {
            assert!(address(invalid).is_none())
        }
        assert!(address("sol y mar").unwrap().contains("sol+y+mar"));
    }
    #[test]
    fn favorites() {
        let path = std::env::temp_dir().join(format!("fav-{}.txt", std::process::id()));
        let mut list = vec![];
        let url = "https://example.org/";
        toggle(&path, &mut list, url).unwrap();
        assert_eq!(read_links(&path), [url]);
        toggle(&path, &mut list, url).unwrap();
        assert!(read_links(&path).is_empty());
        fs::remove_file(path).unwrap();
    }
}
