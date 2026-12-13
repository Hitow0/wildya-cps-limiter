//! `wcl-bench` : banc automatique du prototype (WCL-021).
//!
//! Envoie des clics simulés, marqués `BENCH_TAG`, vers SA PROPRE fenêtre de test, et mesure :
//! - blocage : un appui supprimé par le hook n'atteint pas la fenêtre, le relâchement si ;
//! - Raw Input : voit-il les appuis supprimés par le hook ? (risque R2)
//! - T3 : temps passé dans le callback ;
//! - T4 : Windows retire-t-il un hook trop lent, et le chien de garde le réinstalle-t-il ?
//!
//! Les vrais clics de l'utilisateur ne passent pas par la décision pendant le banc.

#[cfg(not(windows))]
fn main() {
    eprintln!("wcl-bench ne fonctionne que sous Windows.");
}

#[cfg(windows)]
fn main() {
    if let Err(e) = bench::run() {
        eprintln!("Erreur : {e}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
mod bench {
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, Ordering};
    use std::time::{Duration, Instant};
    use wcl_input_probe::limiter::{Config, Mode, Smooth};
    use wcl_input_probe::win::collector::{Collector, Tally};
    use wcl_input_probe::win::{clock, fr, hook, process, take_events, watchdog, wide};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, EndPaint, GetStockObject, PAINTSTRUCT, SetBkMode, TRANSPARENT, TextOutW,
        WHITE_BRUSH,
    };
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN,
        MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEINPUT, SendInput,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        GetSystemMetrics, GetWindowRect, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
        RegisterClassW, SM_CXSCREEN, SM_CYSCREEN, SetProcessDPIAware, WM_LBUTTONDOWN, WM_LBUTTONUP,
        WM_PAINT, WM_QUIT, WM_USER, WNDCLASSW, WS_BORDER, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    };

    static STOP: AtomicBool = AtomicBool::new(false);
    static TARGET_DOWNS: AtomicU64 = AtomicU64::new(0);
    static TARGET_UPS: AtomicU64 = AtomicU64::new(0);
    static LAST_TARGET_DOWN: AtomicI64 = AtomicI64::new(0);
    static TARGET_TID: AtomicU32 = AtomicU32::new(0);

    unsafe extern "system" fn on_ctrl(_kind: u32) -> i32 {
        STOP.store(true, Ordering::SeqCst);
        hook::CFG_SLOW_MS.store(0, Ordering::SeqCst);
        1
    }

    unsafe extern "system" fn target_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_LBUTTONDOWN => {
                TARGET_DOWNS.fetch_add(1, Ordering::Relaxed);
                LAST_TARGET_DOWN.store(clock::now_ticks(), Ordering::Relaxed);
                0
            }
            WM_LBUTTONUP => {
                TARGET_UPS.fetch_add(1, Ordering::Relaxed);
                0
            }
            WM_PAINT => {
                // SAFETY: peinture standard de la fenêtre de ce thread.
                unsafe {
                    let mut ps: PAINTSTRUCT = std::mem::zeroed();
                    let dc = BeginPaint(hwnd, &mut ps);
                    SetBkMode(dc, TRANSPARENT as i32);
                    for (i, line) in [
                        "Banc WCL-021",
                        "Fenêtre de test des clics simulés.",
                        "Ne touche pas la souris.",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let w: Vec<u16> = line.encode_utf16().collect();
                        TextOutW(dc, 16, 16 + 22 * i as i32, w.as_ptr(), w.len() as i32);
                    }
                    EndPaint(hwnd, &ps);
                }
                0
            }
            // SAFETY: traitement par défaut.
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    /// Crée la fenêtre de test sur son propre thread ; renvoie le centre en coordonnées absolues normalisées.
    fn start_target() -> Result<(std::thread::JoinHandle<()>, i32, i32), String> {
        let (tx, rx) = std::sync::mpsc::channel::<Result<(i32, i32), String>>();
        let h = std::thread::spawn(move || {
            let class = wide("WclBenchTarget");
            let title = wide("Banc WCL-021");
            // SAFETY: appels Win32 sur ce thread avec des pointeurs valides pendant toute sa durée.
            unsafe {
                let mut msg: MSG = std::mem::zeroed();
                PeekMessageW(&mut msg, null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
                TARGET_TID.store(GetCurrentThreadId(), Ordering::SeqCst);
                let hinst = GetModuleHandleW(std::ptr::null());
                let mut wc: WNDCLASSW = std::mem::zeroed();
                wc.lpfnWndProc = Some(target_proc);
                wc.hInstance = hinst;
                wc.lpszClassName = class.as_ptr();
                wc.hbrBackground = GetStockObject(WHITE_BRUSH);
                RegisterClassW(&wc);
                let hwnd = CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    class.as_ptr(),
                    title.as_ptr(),
                    WS_POPUP | WS_VISIBLE | WS_BORDER,
                    60,
                    60,
                    320,
                    200,
                    null_mut(),
                    null_mut(),
                    hinst,
                    std::ptr::null(),
                );
                if hwnd.is_null() {
                    let _ = tx.send(Err("fenêtre de test impossible à créer".into()));
                    return;
                }
                let mut r = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                GetWindowRect(hwnd, &mut r);
                let (cx, cy) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
                let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
                let nx =
                    ((f64::from(cx) + 0.5) * 65535.0 / f64::from((sw - 1).max(1))).round() as i32;
                let ny =
                    ((f64::from(cy) + 0.5) * 65535.0 / f64::from((sh - 1).max(1))).round() as i32;
                let _ = tx.send(Ok((nx, ny)));
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    DispatchMessageW(&msg);
                }
                DestroyWindow(hwnd);
            }
        });
        let (nx, ny) = rx.recv().map_err(|e| e.to_string())??;
        Ok((h, nx, ny))
    }

    struct Clicker {
        nx: i32,
        ny: i32,
    }

    impl Clicker {
        fn input(&self, flags: u32) -> INPUT {
            INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: self.nx,
                        dy: self.ny,
                        mouseData: 0,
                        dwFlags: flags | MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                        time: 0,
                        dwExtraInfo: hook::BENCH_TAG,
                    },
                },
            }
        }

        /// Envoie `pairs` couples appui + relâchement d'un coup. Renvoie le nombre d'événements insérés.
        fn send(&self, pairs: usize) -> u32 {
            let mut v = Vec::with_capacity(pairs * 2);
            for _ in 0..pairs {
                v.push(self.input(MOUSEEVENTF_LEFTDOWN));
                v.push(self.input(MOUSEEVENTF_LEFTUP));
            }
            // Banc seulement, jamais l'application : des clics sur la fenêtre du banc pour mesurer
            // le hook (clippy.toml interdit SendInput partout ailleurs).
            // SAFETY: tableau local de `v.len()` INPUT.
            #[allow(clippy::disallowed_methods)]
            unsafe {
                SendInput(
                    v.len() as u32,
                    v.as_ptr(),
                    std::mem::size_of::<INPUT>() as i32,
                )
            }
        }
    }

    struct Snap {
        tally: Tally,
        downs: u64,
        ups: u64,
        raw_bench: u64,
    }

    fn snap(c: &Collector) -> Snap {
        Snap {
            tally: c.settle(),
            downs: TARGET_DOWNS.load(Ordering::SeqCst),
            ups: TARGET_UPS.load(Ordering::SeqCst),
            raw_bench: watchdog::RAW_BENCH_DOWNS.load(Ordering::SeqCst),
        }
    }

    struct Delta {
        hook_presses: u64,
        hook_releases: u64,
        passed: u64,
        blocked: u64,
        releases_blocked: u64,
        downs: u64,
        ups: u64,
        raw_bench: u64,
    }

    fn delta(a: &Snap, b: &Snap) -> Delta {
        Delta {
            hook_presses: b.tally.presses[2] - a.tally.presses[2],
            hook_releases: b.tally.releases[2] - a.tally.releases[2],
            passed: b.tally.passed - a.tally.passed,
            blocked: b.tally.blocked - a.tally.blocked,
            releases_blocked: b.tally.releases_blocked - a.tally.releases_blocked,
            downs: b.downs - a.downs,
            ups: b.ups - a.ups,
            raw_bench: b.raw_bench - a.raw_bench,
        }
    }

    fn verdict(ok: bool) -> &'static str {
        if ok { "OK" } else { "ÉCHEC" }
    }

    fn configure(cfg: Config) {
        hook::set_config(&cfg);
        hook::request_reset();
        std::thread::sleep(Duration::from_millis(80));
    }

    fn print_events() {
        for (t, e) in take_events() {
            println!("    [{} s] {e}", fr(t / 1000.0, 2));
        }
    }

    fn test_block(c: &Collector, k: &Clicker) -> bool {
        println!("\n## Blocage et Raw Input");
        // A. Tout bloquer.
        configure(Config {
            mode: Mode::BlockAll,
            ..Config::default()
        });
        let a = snap(c);
        for _ in 0..10 {
            k.send(1);
            std::thread::sleep(Duration::from_millis(60));
        }
        std::thread::sleep(Duration::from_millis(300));
        let d = delta(&a, &snap(c));
        let ok_a = d.hook_presses == 10
            && d.blocked == 10
            && d.downs == 0
            && d.ups == 10
            && d.releases_blocked == 0;
        println!(
            "A. Tout bloquer, 10 clics : hook {} appuis vus, {} bloqués · fenêtre : {} appuis reçus, {} relâchements reçus · Raw Input : {} appuis marqués vus → {}",
            d.hook_presses,
            d.blocked,
            d.downs,
            d.ups,
            d.raw_bench,
            verdict(ok_a)
        );
        // B. Limite 5, fenêtre seule, 20 clics en 1 s.
        configure(Config {
            mode: Mode::Smart,
            limit: 5,
            smooth: Smooth::Off,
            debounce_ms: 0.0,
        });
        let a = snap(c);
        for _ in 0..20 {
            k.send(1);
            std::thread::sleep(Duration::from_millis(50));
        }
        std::thread::sleep(Duration::from_millis(300));
        let d = delta(&a, &snap(c));
        let ok_b = d.hook_presses == 20
            && d.downs == d.passed
            && d.ups == 20
            && d.passed + d.blocked == 20;
        println!(
            "B. Limite 5, 20 clics en 1 s : hook {} transmis, {} bloqués · fenêtre : {} appuis reçus, {} relâchements reçus · Raw Input : {} appuis marqués vus → {}",
            d.passed,
            d.blocked,
            d.downs,
            d.ups,
            d.raw_bench,
            verdict(ok_b)
        );
        let raw_sees_blocked = d.raw_bench == 20;
        println!(
            "Raw Input {} les appuis supprimés par le hook ({} vus sur 20 envoyés, {} transmis).",
            if raw_sees_blocked {
                "VOIT"
            } else if d.raw_bench == d.passed {
                "NE VOIT PAS"
            } else {
                "voit partiellement"
            },
            d.raw_bench,
            d.passed
        );
        ok_a && ok_b
    }

    fn test_latency(c: &Collector, k: &Clicker, count: usize) -> bool {
        println!(
            "\n## T3 · Temps dans le hook ({count} appuis simulés, limite 18, lissage Standard)"
        );
        configure(Config {
            mode: Mode::Smart,
            limit: 18,
            smooth: Smooth::Standard,
            debounce_ms: 0.0,
        });
        hook::LATENCY.reset();
        let a = snap(c);
        let start = Instant::now();
        let chunk = 50usize;
        let mut sent = 0usize;
        let mut short = 0u64;
        while sent < count && !STOP.load(Ordering::SeqCst) {
            let n = chunk.min(count - sent);
            let before = hook::LATENCY.count();
            let inserted = k.send(n);
            if (inserted as usize) < n * 2 {
                short += (n * 2) as u64 - u64::from(inserted);
            }
            sent += n;
            // Contre-pression : attendre que le hook ait traité ce lot (2 s au plus).
            let t0 = Instant::now();
            while hook::LATENCY.count() < before + u64::from(inserted)
                && t0.elapsed() < Duration::from_secs(2)
            {
                std::thread::yield_now();
            }
        }
        let secs = start.elapsed().as_secs_f64();
        std::thread::sleep(Duration::from_millis(500));
        let d = delta(&a, &snap(c));
        let lat = &hook::LATENCY;
        let us = |p: f64| {
            lat.percentile(p)
                .map(|ns| fr(ns as f64 / 1000.0, 1))
                .unwrap_or("—".into())
        };
        let p99_ok = lat.percentile(99.0).is_some_and(|ns| ns < 1_000_000);
        println!(
            "{} événements mesurés en {} s ({} événements/s) · non insérés par SendInput : {short}",
            lat.count(),
            fr(secs, 1),
            fr(lat.count() as f64 / secs.max(1e-9), 0)
        );
        println!(
            "Temps dans le callback : p50 {} µs · p90 {} µs · p99 {} µs · p99,9 {} µs · max {} µs · au-delà de 1 ms : {}",
            us(50.0),
            us(90.0),
            us(99.0),
            us(99.9),
            fr(lat.max_ns() as f64 / 1000.0, 1),
            lat.over_1ms()
        );
        let ok_deliver = d.downs == d.passed && d.ups == d.hook_releases;
        println!(
            "Cohérence : hook {} appuis ({} transmis, {} bloqués), fenêtre {} appuis reçus, {} relâchements reçus sur {} → {}",
            d.hook_presses,
            d.passed,
            d.blocked,
            d.downs,
            d.ups,
            d.hook_releases,
            verdict(ok_deliver)
        );
        println!("Critère T3 (p99 sous 1 ms) → {}", verdict(p99_ok));
        p99_ok && ok_deliver
    }

    fn test_timeout(c: &Collector, k: &Clicker) -> bool {
        println!(
            "\n## T4a · Hook trop lent, mode « tout bloquer » (le callback dort 1 200 ms sur l'appui simulé)"
        );
        configure(Config {
            mode: Mode::BlockAll,
            ..Config::default()
        });
        hook::CFG_SLOW_MS.store(1200, Ordering::SeqCst);
        let mut leaked = 0u64;
        let mut delays = Vec::new();
        for attempt in 1..=3 {
            if STOP.load(Ordering::SeqCst) {
                break;
            }
            let a = snap(c);
            let sent_at = clock::now_ticks();
            k.send(1);
            std::thread::sleep(Duration::from_millis(1700));
            let d = delta(&a, &snap(c));
            leaked += d.downs.min(d.blocked);
            let delay = if d.downs > 0 {
                let ms = clock::ticks_to_ms(LAST_TARGET_DOWN.load(Ordering::SeqCst))
                    - clock::ticks_to_ms(sent_at);
                delays.push(ms);
                fr(ms, 0)
            } else {
                "—".into()
            };
            println!(
                "Essai {attempt} : décision du hook {} · appui reçu par la fenêtre : {} (après {delay} ms)",
                if d.blocked > 0 {
                    "« bloquer »"
                } else if d.hook_presses > 0 {
                    "« transmettre »"
                } else {
                    "absente"
                },
                if d.downs > 0 { "oui" } else { "non" }
            );
        }
        hook::CFG_SLOW_MS.store(0, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(200));
        let mean = if delays.is_empty() {
            0.0
        } else {
            delays.iter().sum::<f64>() / delays.len() as f64
        };
        println!(
            "Windows n'attend le hook qu'environ {} ms, puis livre l'événement : {leaked} appui(s) que le hook voulait bloquer ont atteint la fenêtre.",
            fr(mean, 0)
        );
        print_events();
        // Réussi si rien n'a fui : un hook lent laisse passer les appuis qu'il voulait bloquer.
        leaked == 0
    }

    fn test_removal(c: &Collector, k: &Clicker) -> bool {
        println!("\n## T4b · Retrait silencieux du hook (simulé), chien de garde actif");
        configure(Config {
            mode: Mode::Smart,
            limit: 20,
            smooth: Smooth::Off,
            debounce_ms: 0.0,
        });
        watchdog::ENABLED.store(true, Ordering::SeqCst);
        let r0 = hook::REINSTALLS.load(Ordering::SeqCst);
        let u0 = hook::UNHOOK_FAILED.load(Ordering::SeqCst);
        hook::request_simulated_removal();
        std::thread::sleep(Duration::from_millis(100));
        let a = snap(c);
        let sent_at = Instant::now();
        k.send(1);
        while hook::REINSTALLS.load(Ordering::SeqCst) == r0
            && sent_at.elapsed() < Duration::from_secs(3)
        {
            std::thread::sleep(Duration::from_millis(5));
        }
        let detect_ms = sent_at.elapsed().as_secs_f64() * 1000.0;
        let reinstalled = hook::REINSTALLS.load(Ordering::SeqCst) > r0;
        std::thread::sleep(Duration::from_millis(100));
        let d = delta(&a, &snap(c));
        print_events();
        println!(
            "Appui envoyé pendant le retrait : vu par le hook {} · reçu par la fenêtre {} · vu par Raw Input {}",
            if d.hook_presses > 0 { "oui" } else { "non" },
            if d.downs > 0 { "oui" } else { "non" },
            if d.raw_bench > 0 { "oui" } else { "non" }
        );
        let a = snap(c);
        k.send(1);
        std::thread::sleep(Duration::from_millis(300));
        let d2 = delta(&a, &snap(c));
        let works = d2.hook_presses == 1;
        println!(
            "Réinstallation : {} après {} ms · ancien hook déjà invalide : {} · clic de contrôle vu par le nouveau hook : {}",
            if reinstalled { "oui" } else { "non" },
            fr(detect_ms, 0),
            if hook::UNHOOK_FAILED.load(Ordering::SeqCst) > u0 {
                "oui"
            } else {
                "non"
            },
            if works { "oui" } else { "non" }
        );
        let ok = reinstalled && works && detect_ms < 1000.0;
        println!(
            "Critère T4 (hook réinstallé en moins d'une seconde, de nouveau fonctionnel) → {}",
            verdict(ok)
        );
        ok
    }

    pub fn run() -> Result<(), String> {
        let mut args = std::env::args().skip(1);
        let mut which = String::from("all");
        let mut count = 100_000usize;
        while let Some(a) = args.next() {
            match a.as_str() {
                "--count" => {
                    count = args
                        .next()
                        .and_then(|v| v.parse().ok())
                        .ok_or("--count N")?
                }
                "block" | "latency" | "timeout" | "removal" | "all" => which = a,
                v => {
                    return Err(format!(
                        "argument inconnu : {v} (block, latency, timeout, removal, all, --count N)"
                    ));
                }
            }
        }
        // SAFETY: appels sans précondition ; gestionnaire 'static.
        unsafe {
            SetProcessDPIAware();
            SetConsoleCtrlHandler(Some(on_ctrl), 1);
        }
        clock::init();
        hook::CFG_BENCH_ONLY.store(true, Ordering::SeqCst);
        hook::IN_SCOPE.store(true, Ordering::SeqCst);
        let collector = Collector::start(None);
        let (target, nx, ny) = start_target()?;
        let wd = watchdog::start()?;
        let hk = hook::start()?;
        std::thread::sleep(Duration::from_millis(300));
        println!("wcl-bench · prototype WCL-021 · ne touche pas la souris pendant le banc.");
        let k = Clicker { nx, ny };
        let cpu0 = process::usage().cpu_s;
        let mut results = Vec::new();
        if which == "all" || which == "block" {
            results.push(("Blocage", test_block(&collector, &k)));
        }
        if which == "all" || which == "latency" {
            results.push(("T3", test_latency(&collector, &k, count)));
        }
        if which == "timeout" {
            results.push(("T4a", test_timeout(&collector, &k)));
        }
        if which == "all" || which == "timeout" || which == "removal" {
            results.push(("T4b", test_removal(&collector, &k)));
        }
        hook::CFG_SLOW_MS.store(0, Ordering::SeqCst);
        let cpu = process::usage().cpu_s - cpu0;
        hook::stop(hk);
        watchdog::stop(wd);
        let tid = TARGET_TID.load(Ordering::SeqCst);
        // SAFETY: thread de la fenêtre de test, avec file de messages.
        unsafe { PostThreadMessageW(tid, WM_QUIT, 0, 0) };
        let _ = target.join();
        let _ = collector.finish();
        let mem = process::usage();
        println!(
            "\nProcessus du banc : {} s de processeur, mémoire {} Mo (pic {} Mo) · enregistrements perdus : {}",
            fr(cpu, 2),
            fr(mem.working_set_mb, 1),
            fr(mem.peak_working_set_mb, 1),
            hook::RING.dropped()
        );
        println!("\n## Bilan");
        for (name, ok) in &results {
            println!("{name} : {}", verdict(*ok));
        }
        Ok(())
    }
}
