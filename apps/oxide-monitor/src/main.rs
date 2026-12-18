#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use egui::{Context, RichText, vec2};
use oxide_ui::*;
use std::{
    collections::{HashMap, VecDeque},
    io,
    sync::mpsc,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{Diagnostics::ToolHelp::*, ProcessStatus::*, SystemInformation::*, Threading::*},
};

struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        // Every Owned is a successful snapshot or process handle and is never cloned.
        unsafe {
            CloseHandle(self.0);
        }
    }
}
fn ticks(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
}
fn pct(n: u64, d: u64) -> Option<f32> {
    (d > 0).then(|| (100. * n as f64 / d as f64).min(100.) as f32)
}
struct Row {
    pid: u32,
    name: String,
    cpu: Option<f32>,
    rss: Option<usize>,
}
struct Report {
    rows: Vec<Row>,
    load: Option<f32>,
    memory: f32,
    used: u64,
    total: u64,
}
#[derive(Default)]
struct Sampler {
    last: Option<(u64, u64)>,
    previous: HashMap<(u32, u64), u64>,
}
impl Sampler {
    fn sample(&mut self) -> io::Result<Report> {
        // Buffers are writable Win32 output structs with required sizes initialized.
        // Handles stay open throughout each call. No write or termination access is requested.
        unsafe {
            let mut mem = MEMORYSTATUSEX {
                dwLength: size_of::<MEMORYSTATUSEX>() as u32,
                ..Default::default()
            };
            let [mut idle, mut kernel, mut user] = [FILETIME::default(); 3];
            if GlobalMemoryStatusEx(&mut mem) == 0
                || GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let total = ticks(kernel) + ticks(user);
            let idle = ticks(idle);
            let (prior, rest) = self.last.unwrap_or((total, idle));
            let elapsed = total.saturating_sub(prior);
            let load = pct(elapsed.saturating_sub(idle.saturating_sub(rest)), elapsed);
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }
            let snap = Owned(snap);
            let mut raw = PROCESSENTRY32W {
                dwSize: size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap.0, &mut raw) == 0 {
                return Err(io::Error::last_os_error());
            }
            let mut rows = Vec::new();
            let mut now = HashMap::new();
            loop {
                let pid = raw.th32ProcessID;
                let len = raw
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(raw.szExeFile.len());
                let mut row = Row {
                    pid,
                    name: String::from_utf16_lossy(&raw.szExeFile[..len]),
                    cpu: None,
                    rss: None,
                };
                let handle =
                    OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid);
                if !handle.is_null() {
                    let h = Owned(handle);
                    let [mut born, mut end, mut k, mut u] = [FILETIME::default(); 4];
                    if GetProcessTimes(h.0, &mut born, &mut end, &mut k, &mut u) != 0 {
                        let key = (pid, ticks(born));
                        let time = ticks(k) + ticks(u);
                        row.cpu = self
                            .previous
                            .get(&key)
                            .and_then(|&prev| pct(time.saturating_sub(prev), elapsed));
                        now.insert(key, time);
                    }
                    let mut info = PROCESS_MEMORY_COUNTERS::default();
                    if K32GetProcessMemoryInfo(
                        h.0,
                        &mut info,
                        size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                    ) != 0
                    {
                        row.rss = Some(info.WorkingSetSize)
                    }
                }
                rows.push(row);
                if Process32NextW(snap.0, &mut raw) == 0 {
                    break;
                }
            }
            self.last = Some((total, idle));
            self.previous = now;
            let used = mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys);
            Ok(Report {
                rows,
                load,
                memory: pct(used, mem.ullTotalPhys).unwrap_or_default(),
                used,
                total: mem.ullTotalPhys,
            })
        }
    }
}
fn percent(p: Option<f32>) -> String {
    p.map_or("—".into(), |x| format!("{x:.1} %"))
}
#[derive(Default)]
struct Monitor {
    data: Option<Report>,
    history: VecDeque<(f32, f32)>,
    filter: String,
    sort: usize,
    error: String,
    paused: bool,
    performance: bool,
    interval: Duration,
}
impl Monitor {
    fn accept(&mut self, s: io::Result<Report>) {
        match s {
            Ok(r) => {
                if let Some(cpu) = r.load {
                    self.history.push_back((cpu, r.memory));
                    if self.history.len() > 60 {
                        self.history.pop_front();
                    }
                }
                self.data = Some(r);
                self.error.clear()
            }
            Err(e) => self.error = e.to_string(),
        }
    }
    fn draw(&mut self, ctx: &Context) {
        egui::TopBottomPanel::top("header")
            .frame(bar(ctx))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(24., 24.), egui::Sense::hover());
                    glyph(ui, Glyph::Monitor, r.center(), 24.);
                    ui.label(RichText::new("Oxide Monitor").strong().size(16.));
                    ui.separator();
                    if ui
                        .button(if self.paused { "Reanudar" } else { "Pausar" })
                        .clicked()
                    {
                        self.paused = !self.paused
                    }
                    ui.label(
                        RichText::new(if self.paused {
                            "En pausa"
                        } else if self.interval.as_secs() == 4 {
                            "Ahorro · cada 4 s"
                        } else {
                            "Normal · cada 1 s"
                        })
                        .color(palette(ctx).muted),
                    );
                });
            });
        if ctx.available_rect().width() > 690. {
            egui::SidePanel::left("sections")
                .exact_width(145.)
                .resizable(false)
                .frame(egui::Frame::new().fill(palette(ctx).base).inner_margin(10))
                .show(ctx, |ui| {
                    for (value, label) in [(false, "Procesos"), (true, "Rendimiento")] {
                        if ui
                            .add_sized(
                                [124., 36.],
                                egui::Button::new(label).selected(self.performance == value),
                            )
                            .clicked()
                        {
                            self.performance = value;
                        }
                    }
                });
        } else {
            egui::TopBottomPanel::top("sections-compact").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.performance, false, "Procesos");
                    ui.selectable_value(&mut self.performance, true, "Rendimiento");
                });
            });
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette(ctx).base).inner_margin(18))
            .show(ctx, |ui| {
                if !self.error.is_empty() {
                    ui.colored_label(palette(ctx).danger, &self.error);
                }
                let Some(r) = &self.data else {
                    ui.spinner();
                    return;
                };
                ui.heading(if self.performance {
                    "Rendimiento"
                } else {
                    "Procesos"
                });
                if self.performance {
                    ui.columns(2, |columns| {
                        for (i, ui) in columns.iter_mut().enumerate() {
                            let color = if i == 0 {
                                palette(ctx).accent
                            } else {
                                palette(ctx).positive
                            };
                            egui::Frame::new()
                                .fill(palette(ctx).card)
                                .inner_margin(14)
                                .corner_radius(5)
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(if i == 0 {
                                            format!("CPU    {}", percent(r.load))
                                        } else {
                                            format!(
                                                "RAM    {}    ·    {:.1} / {:.1} GiB",
                                                percent(Some(r.memory)),
                                                r.used as f64 / 1073741824.,
                                                r.total as f64 / 1073741824.
                                            )
                                        })
                                        .size(17.)
                                        .strong()
                                        .color(color),
                                    );
                                    let (rect, _) = ui.allocate_exact_size(
                                        vec2(ui.available_width(), 180.),
                                        egui::Sense::hover(),
                                    );
                                    for j in 0..=4 {
                                        let y = rect.top() + rect.height() * j as f32 / 4.;
                                        ui.painter().hline(
                                            rect.x_range(),
                                            y,
                                            (1., palette(ctx).base),
                                        );
                                    }
                                    let points: Vec<_> = self
                                        .history
                                        .iter()
                                        .rev()
                                        .enumerate()
                                        .map(|(n, &(a, b))| {
                                            rect.right_bottom()
                                                - vec2(
                                                    rect.width() * n as f32 / 59.,
                                                    rect.height() * (if i == 0 { a } else { b })
                                                        / 100.,
                                                )
                                        })
                                        .collect();
                                    if points.len() > 1 {
                                        ui.painter().add(egui::Shape::line(points, (2., color)));
                                    }
                                });
                        }
                    });
                    ui.label("Historial de CPU y memoria · últimas 60 muestras");
                    return;
                }
                ui.label(format!(
                    "CPU {}    ·    Memoria {}",
                    percent(r.load),
                    percent(Some(r.memory))
                ));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.filter)
                            .hint_text("Nombre o PID")
                            .desired_width(180.),
                    );
                    for (i, l) in ["CPU", "Memoria", "Nombre"].iter().enumerate() {
                        ui.selectable_value(&mut self.sort, i, *l);
                    }
                });
                let q = self.filter.to_lowercase();
                let mut rows: Vec<_> = r
                    .rows
                    .iter()
                    .filter(|p| p.name.to_lowercase().contains(&q) || p.pid.to_string() == q)
                    .collect();
                rows.sort_by(|a, b| match self.sort {
                    0 => b
                        .cpu
                        .partial_cmp(&a.cpu)
                        .unwrap_or(std::cmp::Ordering::Equal),
                    1 => b.rss.cmp(&a.rss),
                    _ => a.name.cmp(&b.name),
                });
                ui.label(format!(
                    "{} procesos    ·    — indica una medición no disponible",
                    rows.len()
                ));
                egui::Frame::new()
                    .fill(palette(ctx).card)
                    .inner_margin(12)
                    .corner_radius(12)
                    .show(ui, |ui| {
                        let row = |ui: &mut egui::Ui, values: [String; 4]| {
                            ui.horizontal(|ui| {
                                let w = ui.available_width() - 320.;
                                for (i, t) in values.into_iter().enumerate() {
                                    ui.add_sized(
                                        [if i == 0 { w } else { 94. }, 24.],
                                        egui::Label::new(&t).truncate(),
                                    )
                                    .on_hover_text(t);
                                }
                            });
                        };
                        row(
                            ui,
                            [
                                "Proceso".into(),
                                "PID".into(),
                                "CPU".into(),
                                "RAM (MiB)".into(),
                            ],
                        );
                        ui.separator();
                        egui::ScrollArea::vertical().show_rows(ui, 24., rows.len(), |ui, range| {
                            for i in range {
                                let p = rows[i];
                                row(
                                    ui,
                                    [
                                        p.name.clone(),
                                        p.pid.to_string(),
                                        percent(p.cpu),
                                        p.rss.map_or("—".into(), |v| {
                                            format!("{:.1}", v as f64 / 1048576.)
                                        }),
                                    ],
                                );
                            }
                        });
                    });
            });
    }
}
fn collect(
    interval: Duration,
    commands: mpsc::Receiver<bool>,
    mut deliver: impl FnMut(io::Result<Report>) -> bool,
) {
    let mut sampler = Sampler::default();
    loop {
        if !deliver(sampler.sample()) {
            break;
        }
        match commands.recv_timeout(interval) {
            Ok(true) => {
                loop {
                    match commands.recv() {
                        Ok(false) => break,
                        Ok(true) => continue,
                        Err(_) => return,
                    }
                }
                sampler = Sampler::default();
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            _ => {}
        }
    }
}
struct Window {
    commands: mpsc::Sender<bool>,
    view: Monitor,
    rx: mpsc::Receiver<io::Result<Report>>,
}
impl eframe::App for Window {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        while let Ok(data) = self.rx.try_recv() {
            if !self.view.paused {
                self.view.accept(data)
            }
        }
        let previous = self.view.paused;
        self.view.draw(ctx);
        if self.view.paused != previous {
            let _ = self.commands.send(self.view.paused);
        }
        vm_frame(ctx, "monitor", self.view.history.len() >= 2);
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "Oxide Monitor",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_icon(app_icon(Glyph::Monitor))
                .with_inner_size([920., 680.])
                .with_min_inner_size([670., 480.]),
            ..Default::default()
        },
        Box::new(|cc| {
            fluent(&cc.egui_ctx);
            let ctx = cc.egui_ctx.clone();
            let (tx, rx) = mpsc::sync_channel(1);
            let interval = Preferences::load().refresh();
            let (commands, receive) = mpsc::channel();
            std::thread::spawn(move || {
                collect(interval, receive, |report| {
                    if tx.send(report).is_err() {
                        return false;
                    }
                    ctx.request_repaint();
                    true
                })
            });
            Ok(Box::new(Window {
                commands,
                view: Monitor {
                    interval,
                    ..Default::default()
                },
                rx,
            }))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_vm() {
        let mut s = Sampler::default();
        assert!(s.sample().unwrap().load.is_none());
        let mut m = Monitor::default();
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_millis(150) {
            std::hint::spin_loop();
        }
        let r = s.sample().unwrap();
        assert!((0.0..=100.0).contains(&r.load.unwrap()));
        assert!(r.total >= r.used && r.used > 0);
        let me = r.rows.iter().find(|p| p.pid == std::process::id()).unwrap();
        assert!(me.rss.unwrap() > 0);
        assert!(me.cpu.unwrap() > 0.);
        m.accept(Ok(r));
        let ctx = Context::default();
        fluent(&ctx);
        let ui = ctx.run(Default::default(), |ctx| m.draw(ctx));
        assert!(!ui.shapes.is_empty());
    }
    #[test]
    fn profile_measurement() {
        let workers = [false, true].map(|eco| {
            std::thread::spawn(move || {
                let pref = Preferences {
                    eco,
                    ..Default::default()
                };
                let (_tx, rx) = mpsc::channel();
                let start = std::time::Instant::now();
                let mut times = vec![];
                collect(pref.refresh(), rx, |sample| {
                    assert!(sample.is_ok());
                    times.push(start.elapsed().as_millis());
                    start.elapsed() < Duration::from_millis(7500)
                });
                println!("PROFILE eco={eco} sample_ms={times:?}");
                times.into_iter().filter(|t| *t < 7500).count()
            })
        });
        let [normal, eco] = workers.map(|w| w.join().unwrap());
        assert!(normal > eco && eco >= 2);
    }
    #[test]
    fn pause_and_resume() {
        let (tx, rx) = mpsc::channel();
        let (output, input) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            collect(Duration::from_millis(100), rx, |report| {
                output.send(report.unwrap().load).is_ok()
            })
        });
        assert_eq!(input.recv().unwrap(), None);
        tx.send(true).unwrap();
        assert!(input.recv_timeout(Duration::from_millis(350)).is_err());
        tx.send(false).unwrap();
        assert_eq!(input.recv_timeout(Duration::from_secs(5)).unwrap(), None);
        drop(tx);
        worker.join().unwrap();
    }
    #[test]
    fn percentages() {
        assert_eq!(pct(1, 4), Some(25.));
        assert_eq!(pct(0, 0), None);
    }
}
