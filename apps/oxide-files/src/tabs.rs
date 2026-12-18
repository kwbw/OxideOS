use super::*;
pub(super) struct Browser {
    tabs: Vec<Files>,
    active: usize,
    serial: u64,
    ops: ops::Manager,
}
impl Browser {
    pub fn new(first: Files) -> Self {
        Self {
            tabs: vec![first],
            active: 0,
            serial: 0,
            ops: ops::Manager::default(),
        }
    }
    fn add(&mut self, ctx: &Context) {
        let mut tab = Files::default();
        let path = &self.tabs[self.active].hist.here;
        self.serial += 1;
        tab.id = self.serial;
        tab.go(
            ctx,
            if path.as_os_str().is_empty() {
                home()
            } else {
                path.clone()
            },
            Visit::New,
        );
        self.tabs.push(tab);
        self.active = self.tabs.len() - 1;
    }
    fn close(&mut self, index: usize) {
        if self.tabs.len() > 1 {
            self.tabs.remove(index);
            if self.active > index {
                self.active -= 1
            }
            self.active = self.active.min(self.tabs.len() - 1);
        }
    }
    fn draw(&mut self, ctx: &Context) {
        let mut add = ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::T));
        let mut close = ctx
            .input(|i| i.modifiers.ctrl && i.key_pressed(Key::W))
            .then_some(self.active);
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::Tab)) {
            self.active = (self.active + 1) % self.tabs.len()
        }
        egui::TopBottomPanel::top("tabs")
            .frame(egui::Frame::new().fill(palette(ctx).base).inner_margin(6))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    add |= action(ui, "+", "Nueva pestaña · Ctrl + T", true).clicked();
                    egui::ScrollArea::horizontal().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, tab) in self.tabs.iter().enumerate() {
                                let p = &tab.hist.here;
                                let title =
                                    p.file_name().unwrap_or(p.as_os_str()).to_string_lossy();
                                let title = if title.is_empty() {
                                    "Abriendo…".to_owned()
                                } else if title.chars().count() > 20 {
                                    format!("{}…", title.chars().take(19).collect::<String>())
                                } else {
                                    title.into_owned()
                                };
                                ui.push_id(tab.id, |ui| {
                                    let r = ui
                                        .selectable_label(
                                            self.active == i,
                                            RichText::new(title).size(15.),
                                        )
                                        .on_hover_text(p.display().to_string());
                                    if r.clicked() {
                                        self.active = i
                                    }
                                    if self.active == i
                                        && (add || ctx.input(|i| i.key_pressed(Key::Tab)))
                                    {
                                        r.scroll_to_me(None)
                                    }
                                    if self.tabs.len() > 1
                                        && ui
                                            .small_button("×")
                                            .on_hover_text("Cerrar pestaña")
                                            .clicked()
                                    {
                                        close = Some(i)
                                    }
                                    ui.separator();
                                });
                            }
                        });
                    });
                });
            });
        if self.ops.active() {
            add = false;
            close = None;
        }
        if let Some(i) = close {
            self.close(i)
        }
        if add {
            self.add(ctx);
            ctx.request_repaint()
        }
        if !self.ops.message.is_empty() {
            egui::TopBottomPanel::bottom("op-result").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Cerrar").clicked() {
                        self.ops.message.clear()
                    }
                    ui.label(&self.ops.message);
                });
            });
        }
        self.tabs[self.active].draw(ctx);
        if let Some(req) = self.tabs[self.active].draft.take() {
            self.ops.draft = Some(req);
        }
        if self.ops.show(ctx) {
            for tab in &mut self.tabs {
                if !tab.hist.here.as_os_str().is_empty() {
                    tab.go(ctx, tab.hist.here.clone(), Visit::Refresh);
                }
            }
            ctx.request_repaint();
        }
    }
}
impl eframe::App for Browser {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.draw(ctx);
        let tab = &mut self.tabs[self.active];
        if vm_frame(ctx, "files", tab.pending.is_none() && !tab.items.is_empty()) {
            if let Some(i) = tab
                .items
                .iter()
                .position(|e| e.name == "01 - Horizonte.png")
            {
                tab.open(ctx, i);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_history_and_last_tab() {
        let mut b = Browser::new(Files::default());
        b.tabs[0].search = "viaje".into();
        b.tabs.push(Files::default());
        b.active = 1;
        assert!(b.tabs[1].search.is_empty());
        b.close(1);
        b.close(0);
        assert_eq!(b.tabs.len(), 1);
        assert_eq!(b.active, 0);
        assert_eq!(b.tabs[0].search, "viaje");
    }

    #[test]
    fn real_tabs_navigate_and_render() {
        let dir = env::temp_dir().join(format!("oxide-tabs-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let file = dir.join("foto.png");
        image::DynamicImage::new_rgb8(240, 160).save(&file).unwrap();
        let ctx = Context::default();
        fluent(&ctx);
        let mut b = Browser::new(Files::default());
        b.tabs[0].go(&ctx, dir.clone(), Visit::New);
        let draw = |browser: &mut Browser| {
            for _ in 0..300 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(880., 580.),
                    )),
                    ..Default::default()
                };
                let out = ctx.run(input, |ctx| browser.draw(ctx));
                if out
                    .textures_delta
                    .set
                    .iter()
                    .any(|(_, d)| d.image.size() == [120, 80])
                {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("No se obtuvo la textura de miniatura");
        };
        draw(&mut b);
        b.tabs[0].search = "foto".into();
        b.add(&ctx);
        draw(&mut b);
        assert_eq!(b.tabs[1].hist.here, dir);
        assert!(b.tabs[1].search.is_empty());
        b.close(1);
        assert_eq!(b.tabs[0].search, "foto");
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
