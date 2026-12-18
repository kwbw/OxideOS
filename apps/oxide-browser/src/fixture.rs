//! Only present in a separately compiled CI binary. No public network is needed.
use super::*;
use std::{
    io::Read,
    net::TcpListener,
    time::{Duration, Instant},
};
pub struct Test {
    origin: String,
    dir: PathBuf,
    phase: u8,
    start: Instant,
}
impl Test {
    pub fn init(root: &mut PathBuf) -> Option<Self> {
        if std::env::var("OXIDE_VM_CHECK").as_deref() != Ok("1") {
            return None;
        }
        *root = std::env::temp_dir().join(format!("oxide-web-fixture-{}", std::process::id()));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut conn in listener.incoming().flatten() {
                std::thread::spawn(move || {
                    let _ = conn.set_read_timeout(Some(Duration::from_secs(4)));
                    let mut buf = [0u8; 4096];
                    let n = conn.read(&mut buf).unwrap_or(0);
                    let (headers, body) = if buf[..n].starts_with(b"GET /download ") {
                        (
                            "Content-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=oxide.txt",
                            "Oxide VM fixture",
                        )
                    } else {
                        (
                            "Content-Type: text/html",
                            "<title>Oxide local fixture</title><h1>Prueba local</h1>",
                        )
                    };
                    let _ = write!(
                        conn,
                        "HTTP/1.1 200 OK\r\n{headers}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                });
            }
        });
        Some(Self {
            origin,
            dir: root.clone(),
            phase: 0,
            start: Instant::now(),
        })
    }
    pub fn step(&mut self, b: &mut Browser, ctx: &Context, frame: &eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(100));
        if !b.error.is_empty() || self.start.elapsed() > Duration::from_secs(48) {
            let notice = b
                .tabs
                .get(b.active)
                .map(|t| t.state.borrow().notice.clone())
                .unwrap_or_default();
            let _ = fs::write(
                "browser-check.txt",
                format!("phase {}: {} {}", self.phase, b.error, notice),
            );
            std::process::exit(3)
        }
        if b.tabs.is_empty() {
            return;
        }
        let url = format!("{}/download", self.origin);
        let target = self.dir.join("sample.bin");
        match self.phase {
            0 => {
                assert!(b.tabs[0].home);
                b.add(frame, ctx, None);
                b.go(&self.origin);
                assert!(!b.tabs[1].home);
                self.phase = 1;
            }
            1 if b.tabs.len() == 2 && b.tabs[1].state.borrow().title == "Oxide local fixture" => {
                toggle(&b.bookmarks, &mut b.links, &self.origin).unwrap();
                assert_eq!(read_links(&b.bookmarks), [self.origin.clone()]);
                b.select(0);
                b.select(1);
                b.go(&url);
                self.phase = 2;
            }
            2 => {
                let pending = b.tabs[1].state.borrow().pending.clone();
                if pending.as_ref() == Some(&url) {
                    assert!(!target.exists());
                    b.approve(url, target);
                    self.phase = 3;
                }
            }
            3 if b.tabs[1].state.borrow().done => {
                assert_eq!(fs::read(&target).unwrap(), b"Oxide VM fixture");
                fs::write("browser-check.txt", "tabs bookmarks download OK").unwrap();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            _ => {}
        }
    }
}
