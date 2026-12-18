use super::*;
use std::{
    ptr::null_mut,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, SystemInformation::GetLocalTime},
    UI::{Shell::*, WindowsAndMessaging::*},
};

#[derive(Debug)]
struct Task {
    handle: isize,
    pid: u32,
    title: String,
    minimized: bool,
}
impl Task {
    fn hwnd(&self) -> HWND {
        self.handle as HWND
    }
    fn activate(&self, minimize: bool) -> bool {
        // A window may disappear or be recycled between enumeration and activation.
        unsafe {
            let mut pid = 0;
            let h = self.hwnd();
            if GetWindowThreadProcessId(h, &mut pid) == 0 || pid != self.pid {
                return false;
            }
            if minimize {
                return ShowWindowAsync(h, SW_MINIMIZE) != 0;
            }
            if IsIconic(h) != 0 {
                ShowWindowAsync(h, SW_RESTORE);
            }
            SetForegroundWindow(h) != 0
        }
    }
}
fn describe(h: HWND) -> Option<Task> {
    unsafe {
        if IsWindowVisible(h) == 0
            || !GetWindow(h, GW_OWNER).is_null()
            || GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0
        {
            return None;
        }
        let mut buf = [0u16; 260];
        let mut pid = 0;
        if GetWindowThreadProcessId(h, &mut pid) == 0 {
            return None;
        }
        let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
        if n == 0 {
            return None;
        }
        let title = String::from_utf16_lossy(&buf[..n as usize]);
        if title == "Program Manager" {
            return None;
        }
        Some(Task {
            pid,
            handle: h as isize,
            title,
            minimized: IsIconic(h) != 0,
        })
    }
}
unsafe extern "system" fn collect(h: HWND, ptr: LPARAM) -> i32 {
    if let Some(t) = describe(h) {
        // EnumWindows invokes this callback synchronously, while the Vec is exclusively borrowed.
        unsafe { (&mut *(ptr as *mut Vec<Task>)).push(t) }
    }
    1
}
fn tasks() -> Vec<Task> {
    let mut out: Vec<Task> = vec![];
    unsafe {
        EnumWindows(Some(collect), (&mut out as *mut Vec<Task>) as isize);
    }
    out.retain(|t| t.pid != std::process::id());
    out
}

const TRAY_EVENT: u32 = WM_APP + 42;
static SHOW: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn handler(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == TRAY_EVENT {
        if matches!(l as u32, WM_LBUTTONUP | WM_RBUTTONUP) {
            SHOW.store(true, Ordering::Relaxed);
        }
        return 0;
    }
    unsafe { DefWindowProcW(h, msg, w, l) }
}
fn wide<const N: usize>(s: &str) -> [u16; N] {
    let mut data = [0; N];
    for (slot, v) in data.iter_mut().take(N - 1).zip(s.encode_utf16()) {
        *slot = v;
    }
    data
}
struct Tray {
    window: isize,
    installed: bool,
}
impl Tray {
    fn new() -> Self {
        unsafe {
            let class = wide::<32>("OxideBar.Events");
            let instance = GetModuleHandleW(null_mut());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(handler),
                lpszClassName: class.as_ptr(),
                hInstance: instance,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                instance,
                null_mut(),
            );
            let mut tray = Self {
                window: hwnd as isize,
                installed: false,
            };
            if !hwnd.is_null() {
                let mut data = tray.data();
                data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
                data.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
                data.uCallbackMessage = TRAY_EVENT;
                data.szTip = wide("Oxide · Mostrar barra de tareas");
                tray.installed = Shell_NotifyIconW(NIM_ADD, &data) != 0;
            }
            tray
        }
    }
    fn data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window as HWND,
            uID: 1,
            ..Default::default()
        }
    }
    fn notify(&self, text: &str) -> bool {
        if !self.installed {
            return false;
        }
        let mut d = self.data();
        d.uFlags = NIF_INFO;
        d.szInfoTitle = wide("OxideOS");
        d.szInfo = wide(text);
        d.dwInfoFlags = NIIF_INFO | NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME;
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &d) != 0 }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            if self.installed {
                Shell_NotifyIconW(NIM_DELETE, &self.data());
            }
            if self.window != 0 {
                DestroyWindow(self.window as HWND);
            }
        }
    }
}
fn dock_window() -> HWND {
    unsafe { FindWindowW(null_mut(), wide::<48>("Oxide Crystal Dock").as_ptr()) }
}
fn taskbar() -> HWND {
    unsafe { FindWindowW(wide::<32>("Shell_TrayWnd").as_ptr(), null_mut()) }
}
// A process wait consumes no polling cycles and survives an unexpected Dock exit.
pub fn watch_dock() {
    use windows_sys::Win32::System::Threading::*;
    let Some(pid) = std::env::args().nth(2).and_then(|s| s.parse::<u32>().ok()) else {
        return;
    };
    unsafe {
        let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if process.is_null() {
            return;
        }
        let mut owner = 0;
        let dock = dock_window();
        let bar = taskbar();
        GetWindowThreadProcessId(dock, &mut owner);
        if owner == pid && IsWindowVisible(dock) != 0 && IsWindowVisible(bar) != 0 {
            ShowWindowAsync(bar, SW_HIDE);
            WaitForSingleObject(process, INFINITE);
            if taskbar() == bar && IsWindowVisible(bar) == 0 {
                ShowWindowAsync(bar, SW_SHOWNOACTIVATE);
            }
        }
        CloseHandle(process);
    }
}
struct Bar {
    companion: bool,
    guard_started: bool,
    hidden: bool,
    root: PathBuf,
    tray: Tray,
    windows: Vec<Task>,
    last: Option<Instant>,
    refresh: Duration,
    expanded: bool,
    positioned: bool,
    opaque: bool,
    shape: Option<(i32, i32, bool, bool)>,
    notice: String,
    tab: usize,
    events: Vec<String>,
}
impl Bar {
    fn dock(&self, ctx: &Context) {
        let mut area = RECT::default();
        if unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0) }
            == 0
        {
            return;
        }
        let scale = ctx.pixels_per_point();
        if !self.companion && unsafe { IsWindowVisible(taskbar()) } == 0 {
            area.bottom = unsafe { GetSystemMetrics(SM_CYSCREEN) };
        }
        let width = ((area.right - area.left) as f32 / scale - 18.).clamp(360., 594.);
        let height = if self.expanded { 290. } else { 50. };
        let x = area.left as f32 / scale + ((area.right - area.left) as f32 / scale - width) * 0.5;
        let y = (area.bottom as f32 / scale - height - 8.).max(area.top as f32 / scale);
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(width, height)));
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x, y)));
    }
    fn event(&mut self, msg: String) {
        self.notice = msg.clone();
        self.events.insert(0, msg);
        self.events.truncate(16);
    }
    fn launch(&mut self, index: usize) {
        let tile = &TILES[index];
        let (title, cmd) = (tile.title, command(&self.root, tile));
        let msg = match cmd.and_then(|mut cmd| cmd.spawn().map(|_| ()).map_err(|e| e.to_string())) {
            Ok(()) => format!("Abierto · {title}"),
            Err(e) => {
                self.tray.notify("No se pudo iniciar una aplicación");
                format!("Error · {e}")
            }
        };
        self.event(msg)
    }
    fn change(&mut self, ctx: &Context, tab: usize) {
        self.expanded = !self.expanded || self.tab != tab;
        self.tab = tab;
        self.dock(ctx)
    }
}
impl eframe::App for Bar {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        glass::shape(frame, self.expanded, self.opaque, &mut self.shape);
        if SHOW.swap(false, Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.positioned = false;
        }
        if !self.companion && !self.guard_started && unsafe { IsWindowVisible(dock_window()) } != 0
        {
            self.guard_started = true;
            if Command::new(self.root.join("oxide-start.exe"))
                .arg("--restore-taskbar")
                .arg(std::process::id().to_string())
                .spawn()
                .is_err()
            {
                self.event("Se conserva la barra de Windows".into());
            }
        }
        if !self.positioned {
            self.dock(ctx);
            self.positioned = true;
        }
        if self.last.is_none_or(|t| t.elapsed() >= self.refresh) {
            let hidden = unsafe { IsWindowVisible(taskbar()) } == 0;
            if hidden != self.hidden {
                self.hidden = hidden;
                self.dock(ctx);
            }
            self.windows = tasks();
            self.last = Some(Instant::now());
        }
        ctx.request_repaint_after(self.refresh);
        if self.expanded && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.change(ctx, self.tab)
        }
        let mut action = None;
        let p = palette(ctx);
        let bg = if ctx.style().visuals.dark_mode {
            egui::Color32::from_rgb(20, 54, 60)
        } else {
            egui::Color32::from_rgb(196, 240, 239)
        };
        let radius = if self.expanded { 22 } else { 32 };
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(bg)
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        egui::Color32::from_white_alpha(145),
                    ))
                    .corner_radius(radius as u8)
                    .inner_margin(egui::Margin::symmetric(16, 5)),
            )
            .show(ctx, |ui| {
                if self.expanded {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if ui.selectable_label(self.tab == 0, "Ventanas").clicked() {
                            self.tab = 0;
                        }
                        if ui.selectable_label(self.tab == 1, "Avisos").clicked() {
                            self.tab = 1;
                        }
                        ui.checkbox(&mut self.opaque, "Opaco");
                        if ui.button("Salir").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.heading(if self.tab == 0 {
                        "Ventanas abiertas"
                    } else {
                        "Avisos de Oxide"
                    });
                    egui::ScrollArea::vertical()
                        .id_salt(self.tab)
                        .max_height(121.)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if self.tab == 0 {
                                if self.windows.is_empty() {
                                    ui.label("No hay otras ventanas abiertas.");
                                }
                                for (i, t) in self.windows.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        if ui
                                            .add_enabled(
                                                !t.minimized,
                                                egui::Button::new("Minimizar"),
                                            )
                                            .clicked()
                                        {
                                            action = Some((i, true));
                                        }
                                        if ui
                                            .button(if t.minimized {
                                                "Restaurar"
                                            } else {
                                                "Activar"
                                            })
                                            .clicked()
                                        {
                                            action = Some((i, false));
                                        }
                                        ui.add(egui::Label::new(&t.title).truncate())
                                            .on_hover_text(&t.title);
                                    });
                                }
                            } else {
                                ui.horizontal(|ui| {
                                    if ui.button("Enviar aviso de prueba").clicked() {
                                        let ok = self
                                            .tray
                                            .notify("Barra activa. Puedes cerrarla con Salir.");
                                        let status = if ok {
                                            "Aviso enviado a Windows"
                                        } else {
                                            "Aviso local · Bandeja no disponible"
                                        };
                                        self.event(status.into());
                                    }
                                    if ui.button("Limpiar").clicked() {
                                        self.events.clear();
                                        self.notice.clear();
                                    }
                                });
                                if self.events.is_empty() {
                                    ui.label("Sin avisos pendientes");
                                }
                                for msg in &self.events {
                                    ui.label(msg);
                                }
                            }
                        });
                    ui.separator();
                }
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    let room = ui.available_width();
                    let icons = [
                        (0, Glyph::Files),
                        (1, Glyph::Photos),
                        (7, Glyph::Browser),
                        (6, Glyph::Writer),
                        (2, Glyph::Monitor),
                    ];
                    let reserve = if room > 452. { 173. } else { 113. };
                    let slot = ((room - reserve) / 7. - 4.).clamp(25., 58.);
                    let button =
                        |ui: &mut egui::Ui, title: &str, icon: Option<Glyph>, running: bool| {
                            let (r, res) =
                                ui.allocate_exact_size(vec2(slot, 36.), egui::Sense::click());
                            res.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title)
                            });
                            let p = palette(ui.ctx());
                            if res.hovered() || res.has_focus() {
                                ui.painter().rect_filled(r, 12, p.active);
                            }
                            let c = r.center();
                            if let Some(g) = icon {
                                glyph(ui, g, c, slot.min(30.));
                            } else {
                                ui.painter()
                                    .circle_stroke(c - vec2(2., 2.), 8., (2., p.text));
                                ui.painter().line_segment(
                                    [c + vec2(4., 4.), c + vec2(10., 10.)],
                                    (2.4, p.text),
                                );
                            }
                            if running {
                                ui.painter().rect_filled(
                                    egui::Rect::from_center_size(r.center_bottom(), vec2(16., 3.)),
                                    2,
                                    p.accent,
                                );
                            }
                            res.on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(title)
                                .clicked()
                        };
                    for search in [false, true] {
                        let name = if search {
                            "Buscar en Windows"
                        } else {
                            "Inicio de Windows"
                        };
                        if button(ui, name, (!search).then_some(Glyph::Start), false)
                            && !glass::shell(search)
                        {
                            self.event(format!("No se pudo abrir {name}"));
                        }
                    }
                    for (index, g) in icons {
                        let tile = &TILES[index];
                        let active = self.windows.iter().position(|t| t.title == tile.title);
                        if button(ui, tile.title, Some(g), active.is_some()) {
                            if let Some(i) = active.filter(|_| !ctx.input(|i| i.modifiers.shift)) {
                                action = Some((i, false));
                            } else {
                                self.launch(index);
                            }
                        }
                    }
                    ui.separator();
                    let (rect, r) = ui.allocate_exact_size(vec2(29., 35.), egui::Sense::click());
                    let c = rect.center();
                    for d in [-1., 1.] {
                        ui.painter()
                            .line_segment([c + vec2(d * 6., 3.), c - vec2(0., 3.)], (2., p.text));
                    }
                    if r.on_hover_text("Ventanas abiertas").clicked() {
                        self.last = None;
                        self.change(ctx, 0);
                    }
                    if room > 452. {
                        for network in [true, false] {
                            let (label, uri) = if network {
                                ("Red e Internet", "ms-settings:network-status")
                            } else {
                                ("Sonido", "ms-settings:sound")
                            };
                            let (rect, r) =
                                ui.allocate_exact_size(vec2(26., 34.), egui::Sense::click());
                            r.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                            });
                            let painter = ui.painter();
                            let c = rect.center();
                            let ink = if r.hovered() { p.accent } else { p.text };
                            if network {
                                painter.circle_filled(c + vec2(0., 5.), 1.6, ink);
                                for radius in [5., 9., 13.] {
                                    let points = (0..15)
                                        .map(|n| {
                                            let angle = (n as f32 - 7.) * 0.115;
                                            c + vec2(0., 6.)
                                                + vec2(angle.sin(), -angle.cos()) * radius
                                        })
                                        .collect();
                                    painter.add(egui::Shape::line(points, (1.6, ink)));
                                }
                            } else {
                                painter.rect_filled(
                                    egui::Rect::from_center_size(c - vec2(6., 0.), vec2(5., 7.)),
                                    1,
                                    ink,
                                );
                                painter.add(egui::Shape::convex_polygon(
                                    vec![
                                        c + vec2(-5., -3.),
                                        c + vec2(0., -7.),
                                        c + vec2(0., 7.),
                                        c + vec2(-5., 3.),
                                    ],
                                    ink,
                                    egui::Stroke::NONE,
                                ));
                                for radius in [5., 9.] {
                                    let points = (0..15)
                                        .map(|n| {
                                            let a = (n as f32 - 7.) * 0.105;
                                            c + vec2(a.cos(), a.sin()) * radius
                                        })
                                        .collect();
                                    painter.add(egui::Shape::line(points, (1.6, ink)));
                                }
                            }
                            if r.on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(label)
                                .clicked()
                            {
                                let target = wide::<48>(uri);
                                let result = unsafe {
                                    ShellExecuteW(
                                        null_mut(),
                                        null_mut(),
                                        target.as_ptr(),
                                        null_mut(),
                                        null_mut(),
                                        SW_SHOWNORMAL,
                                    )
                                };
                                if result as isize <= 32 {
                                    self.event(format!("No se pudo abrir {label}"));
                                }
                            }
                        }
                    }
                    let mut clock = SYSTEMTIME::default();
                    unsafe {
                        GetLocalTime(&mut clock);
                    }
                    if ui
                        .add(
                            egui::Button::new(format!("{:02}:{:02}", clock.wHour, clock.wMinute))
                                .frame(false),
                        )
                        .on_hover_text(format!("Avisos y opciones · {}", self.notice))
                        .clicked()
                    {
                        self.change(ctx, 1);
                    }
                });
            });
        if let Some((i, min)) = action {
            if !self.windows[i].activate(min) {
                self.event("Windows no permitió cambiar la ventana".into())
            }
            self.last = None;
        }
        vm_frame(ctx, "bar", true);
    }
}
pub fn run(root: PathBuf) -> eframe::Result {
    let existing = dock_window();
    if !existing.is_null() {
        unsafe {
            ShowWindowAsync(existing, SW_RESTORE);
            SetForegroundWindow(existing);
        }
        return Ok(());
    }
    eframe::run_native(
        "Oxide Crystal Dock",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([594., 50.])
                .with_icon(app_icon(Glyph::Start))
                .with_transparent(true)
                .with_taskbar(false)
                .with_decorations(false)
                .with_always_on_top()
                .with_resizable(false),
            ..Default::default()
        },
        Box::new(|cc| {
            fluent(&cc.egui_ctx);
            let tray = Tray::new();
            let status = if tray.installed {
                "Barra de Oxide activa"
            } else {
                "Barra activa sin bandeja del sistema"
            }
            .to_owned();
            Ok(Box::new(Bar {
                root,
                tray,
                hidden: false,
                guard_started: false,
                companion: std::env::args_os()
                    .nth(1)
                    .is_some_and(|a| a == "--companion"),
                windows: vec![],
                last: None,
                refresh: Preferences::load().refresh(),
                expanded: false,
                positioned: false,
                opaque: false,
                shape: None,
                notice: status.clone(),
                events: vec![status],
                tab: 0,
            }))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vm_native_window() {
        let class = wide::<16>("STATIC");
        let title = wide::<32>("Oxide VM fixture");
        unsafe {
            let h = CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                20,
                20,
                220,
                120,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null_mut()),
                null_mut(),
            );
            assert!(!h.is_null());
            let t = describe(h).unwrap();
            assert_eq!(t.title, "Oxide VM fixture");
            ShowWindow(h, SW_MINIMIZE);
            assert!(describe(h).unwrap().minimized);
            ShowWindow(h, SW_RESTORE);
            assert!(!describe(h).unwrap().minimized);
            DestroyWindow(h);
            assert!(!t.activate(false));
        }
    }
    #[test]
    fn tray_callback() {
        let tray = Tray::new();
        assert_ne!(tray.window, 0);
        if tray.installed {
            assert!(tray.notify("Prueba de notificación de OxideOS"));
            println!("Oxide tray add and notification accepted");
        } else {
            println!("Oxide tray unavailable in this session");
        }
        unsafe {
            SendMessageW(tray.window as HWND, TRAY_EVENT, 1, WM_LBUTTONUP as isize);
        }
        assert!(SHOW.swap(false, Ordering::Relaxed));
    }
}
