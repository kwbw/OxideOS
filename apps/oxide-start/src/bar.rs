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
struct Bar {
    root: PathBuf,
    tray: Tray,
    windows: Vec<Task>,
    last: Option<Instant>,
    refresh: Duration,
    expanded: bool,
    positioned: bool,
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
        let width = ((area.right - area.left) as f32 / scale - 18.).clamp(400., 1060.);
        let height = if self.expanded { 290. } else { 64. };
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
    fn launch(&mut self, i: Option<usize>) {
        let (title, cmd) = if let Some(index) = i {
            let tile = &TILES[index];
            (tile.title, command(&self.root, tile))
        } else {
            (
                "Inicio",
                Ok(Command::new(self.root.join("oxide-start.exe"))),
            )
        };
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
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if SHOW.swap(false, Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.positioned = false;
        }
        if !self.positioned {
            self.dock(ctx);
            self.positioned = true;
        }
        if self.last.is_none_or(|t| t.elapsed() >= self.refresh) {
            self.windows = tasks();
            self.last = Some(Instant::now());
        }
        ctx.request_repaint_after(self.refresh);
        if self.expanded && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.change(ctx, self.tab)
        }
        let mut action = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette(ctx).panel).inner_margin(10))
            .show(ctx, |ui| {
                if self.expanded {
                    ui.set_max_width(ui.available_width());
                    ui.heading(if self.tab == 0 {
                        "Ventanas abiertas"
                    } else {
                        "Avisos de Oxide"
                    });
                    egui::ScrollArea::vertical()
                        .id_salt(self.tab)
                        .max_height(165.)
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
                    let width = ui.available_width();
                    if primary(ui, "Inicio").clicked() {
                        self.launch(None)
                    }
                    for (i, title, min) in [
                        (0, "Files", 475.),
                        (1, "Photos", 545.),
                        (6, "Writer", 625.),
                        (7, "Browser", 720.),
                        (2, "Monitor", 805.),
                    ] {
                        if width >= min && ui.button(title).clicked() {
                            self.launch(Some(i))
                        }
                    }
                    ui.separator();
                    if ui
                        .selectable_label(
                            self.expanded && self.tab == 0,
                            format!("Ventanas ({})", self.windows.len()),
                        )
                        .clicked()
                    {
                        self.last = None;
                        self.change(ctx, 0)
                    }
                    if ui
                        .selectable_label(self.expanded && self.tab == 1, "Avisos")
                        .on_hover_text(&self.notice)
                        .clicked()
                    {
                        self.change(ctx, 1)
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Salir").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close)
                        }
                        if width > 430. {
                            let mut clock = SYSTEMTIME::default();
                            unsafe {
                                GetLocalTime(&mut clock);
                            }
                            ui.label(format!("{:02}:{:02}", clock.wHour, clock.wMinute));
                        }
                        if ui.available_width() > 130. {
                            let status = RichText::new(&self.notice).color(palette(ctx).muted);
                            ui.add(egui::Label::new(status).truncate());
                        }
                    });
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
    eframe::run_native(
        "Oxide Barra",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([980., 64.])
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
                windows: vec![],
                last: None,
                refresh: Preferences::load().refresh(),
                expanded: false,
                positioned: false,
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
