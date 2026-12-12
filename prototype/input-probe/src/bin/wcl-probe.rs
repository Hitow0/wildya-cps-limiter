//! `wcl-probe` : hook souris sans interface, pour les tests manuels T1, T2, T5 à T9.
//! Journal console en direct, résumé à la fin, CSV de chaque événement.

#[cfg(not(windows))]
fn main() {
    eprintln!("wcl-probe ne fonctionne que sous Windows.");
}

#[cfg(windows)]
fn main() {
    if let Err(e) = app::run() {
        eprintln!("Erreur : {e}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
mod app {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use wcl_input_probe::limiter::{Config, Mode, Smooth};
    use wcl_input_probe::win::collector::{Collector, Tally};
    use wcl_input_probe::win::{clock, fr, hook, process, record, scope, take_events, watchdog};
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;

    static STOP: AtomicBool = AtomicBool::new(false);

    unsafe extern "system" fn on_ctrl(_kind: u32) -> i32 {
        STOP.store(true, Ordering::SeqCst);
        1
    }

    const HELP: &str = "\
wcl-probe : prototype du moteur d'entrée (WCL-021). Ne fabrique aucun clic.

Options :
  --mode limit|block-all|observe|no-debounce   défaut : limit
  --limit N            1 à 20, défaut 18
  --smooth off|standard|fort                   défaut : standard
  --debounce MS        0 à 10, défaut 0
  --scope minecraft|global                     défaut : minecraft
  --right              limiter aussi le clic droit
  --duration S         arrêt automatique après S secondes (défaut : Ctrl+C)
  --csv FICHIER        défaut : wcl-probe-<horodatage>.csv
  --no-watchdog        ne pas réinstaller le hook s'il devient muet
  --quiet              pas de ligne par seconde
";

    struct Args {
        cfg: Config,
        global: bool,
        right: bool,
        duration: Option<f64>,
        csv: String,
        watchdog: bool,
        quiet: bool,
    }

    fn parse() -> Result<Args, String> {
        let mut a = Args {
            cfg: Config::default(),
            global: false,
            right: false,
            duration: None,
            csv: format!(
                "wcl-probe-{}.csv",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            ),
            watchdog: true,
            quiet: false,
        };
        let mut it = std::env::args().skip(1);
        while let Some(k) = it.next() {
            let mut val = || it.next().ok_or(format!("valeur manquante après {k}"));
            match k.as_str() {
                "--mode" => {
                    a.cfg.mode = match val()?.as_str() {
                        "limit" => Mode::Smart,
                        "block-all" => Mode::BlockAll,
                        "observe" => Mode::Observe,
                        "no-debounce" => Mode::NoDebounce,
                        v => return Err(format!("mode inconnu : {v}")),
                    }
                }
                "--limit" => {
                    a.cfg.limit = val()?.parse().map_err(|_| "limite invalide")?;
                    if !(1..=20).contains(&a.cfg.limit) {
                        return Err("la limite va de 1 à 20".into());
                    }
                }
                "--smooth" => {
                    a.cfg.smooth = match val()?.as_str() {
                        "off" => Smooth::Off,
                        "standard" => Smooth::Standard,
                        "fort" => Smooth::Fort,
                        v => return Err(format!("lissage inconnu : {v}")),
                    }
                }
                "--debounce" => {
                    a.cfg.debounce_ms = val()?.parse().map_err(|_| "debounce invalide")?;
                    if !(0.0..=10.0).contains(&a.cfg.debounce_ms) {
                        return Err("le debounce va de 0 à 10 ms".into());
                    }
                }
                "--scope" => {
                    a.global = match val()?.as_str() {
                        "global" => true,
                        "minecraft" => false,
                        v => return Err(format!("périmètre inconnu : {v}")),
                    }
                }
                "--right" => a.right = true,
                "--duration" => a.duration = Some(val()?.parse().map_err(|_| "durée invalide")?),
                "--csv" => a.csv = val()?,
                "--no-watchdog" => a.watchdog = false,
                "--quiet" => a.quiet = true,
                "-h" | "--help" => {
                    print!("{HELP}");
                    std::process::exit(0);
                }
                v => return Err(format!("option inconnue : {v}\n\n{HELP}")),
            }
        }
        Ok(a)
    }

    fn describe(a: &Args) -> String {
        let mode = match a.cfg.mode {
            Mode::Smart => format!(
                "Smart, limite {}, lissage {}, debounce {} ms",
                a.cfg.limit,
                match a.cfg.smooth {
                    Smooth::Off => "désactivé",
                    Smooth::Standard => "standard",
                    Smooth::Fort => "fort",
                },
                fr(a.cfg.debounce_ms, 0)
            ),
            Mode::BlockAll => "TOUT BLOQUER (aucun appui ne passe)".into(),
            Mode::Observe => "observation (rien n'est bloqué)".into(),
            Mode::NoDebounce => "No Debounce (rien n'est bloqué)".into(),
        };
        format!(
            "{mode} · périmètre {} · boutons {}",
            if a.global { "global" } else { "Minecraft" },
            if a.right { "gauche et droit" } else { "gauche" }
        )
    }

    fn print_events() {
        for (t, e) in take_events() {
            println!("[{:>8} s] {e}", fr(t / 1000.0, 1));
        }
    }

    pub fn run() -> Result<(), String> {
        let a = parse()?;
        clock::init();
        hook::set_config(&a.cfg);
        hook::CFG_RIGHT.store(a.right, Ordering::Relaxed);
        watchdog::ENABLED.store(a.watchdog, Ordering::Relaxed);
        // SAFETY: gestionnaire 'static.
        unsafe { SetConsoleCtrlHandler(Some(on_ctrl), 1) };

        println!("wcl-probe · prototype WCL-021 · {}", describe(&a));
        println!(
            "Processus élevé (administrateur) : {}",
            match scope::self_elevated() {
                Some(true) => "oui",
                Some(false) => "non",
                None => "inconnu",
            }
        );
        let file = std::fs::File::create(&a.csv).map_err(|e| format!("CSV {} : {e}", a.csv))?;
        let collector = Collector::start(Some(file));
        let wd = watchdog::start()?;
        let sc = scope::start(a.global)?;
        let hk = hook::start()?;
        println!("Hook installé. Ctrl+C pour arrêter.\n");

        let begin = Instant::now();
        let cpu0 = process::usage().cpu_s;
        let mut last_print = Instant::now();
        let mut last_active = false;
        while !STOP.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
            print_events();
            if a.duration
                .is_some_and(|d| begin.elapsed().as_secs_f64() >= d)
            {
                break;
            }
            if !a.quiet && last_print.elapsed() >= Duration::from_secs(1) {
                last_print = Instant::now();
                let now = clock::now_ms();
                let t = collector.snapshot();
                let (d, p, b) = t.last_second(now);
                if d > 0 || last_active {
                    println!(
                        "[{:>8} s] CPS détectés {d:>2} · transmis {p:>2} · bloqués {b:>2} | session : {} transmis, {} bloqués",
                        fr(now / 1000.0, 1),
                        t.passed,
                        t.blocked
                    );
                }
                last_active = d > 0;
            }
        }
        let elapsed = begin.elapsed().as_secs_f64();
        let cpu = process::usage().cpu_s - cpu0;
        hook::stop(hk);
        scope::stop(sc);
        watchdog::stop(wd);
        print_events();
        let t = collector.finish();
        summary(&a, &t, elapsed, cpu);
        Ok(())
    }

    fn summary(a: &Args, t: &Tally, elapsed: f64, cpu: f64) {
        let o = &t.outcomes;
        let lat = &hook::LATENCY;
        let us = |p: f64| {
            lat.percentile(p)
                .map(|ns| fr(ns as f64 / 1000.0, 1))
                .unwrap_or("—".into())
        };
        let raw_left = watchdog::RAW_LEFT_DOWNS.load(Ordering::Relaxed);
        let mem = process::usage();
        println!(
            "\n=== Résumé · {} · durée {} s ===",
            describe(a),
            fr(elapsed, 1)
        );
        println!(
            "Appuis vus par le hook : {} physiques, {} injectés (ignorés), {} hors périmètre, {} bouton non limité",
            t.presses[0],
            t.presses[1],
            o[record::OUT_SCOPE as usize],
            o[record::OUT_NOT_LIMITED as usize]
        );
        println!(
            "Appuis filtrés : {} · transmis {} · bloqués {} (limite {}, même tick {}, rafale {}, rebond {}, tout bloquer {})",
            t.filtered_presses, t.passed, t.blocked, o[1], o[2], o[3], o[4], o[5]
        );
        println!(
            "Pics sur 1 s glissante : {} appuis filtrés détectés, {} transmis",
            t.peak_detected_1s, t.peak_passed_1s
        );
        println!(
            "Relâchements : {} vus, {} bloqués",
            t.releases.iter().sum::<u64>(),
            t.releases_blocked
        );
        println!(
            "Raw Input : {} appuis gauche, {} droit, dont {} sans périphérique (injectés) · hook : {} appuis gauche · écart gauche : {}",
            raw_left,
            watchdog::RAW_RIGHT_DOWNS.load(Ordering::Relaxed),
            watchdog::RAW_NO_DEVICE_DOWNS.load(Ordering::Relaxed),
            t.left_presses_all,
            raw_left as i64 - t.left_presses_all as i64
        );
        println!(
            "Temps dans le hook ({} événements filtrés) : p50 {} µs · p99 {} µs · p99,9 {} µs · max {} µs · au-delà de 1 ms : {}",
            lat.count(),
            us(50.0),
            us(99.0),
            us(99.9),
            fr(lat.max_ns() as f64 / 1000.0, 1),
            lat.over_1ms()
        );
        println!(
            "Hook : {} appels, {} réinstallations, {} détections du chien de garde, {} enregistrements perdus",
            hook::HOOK_CALLS.load(Ordering::Relaxed),
            hook::REINSTALLS.load(Ordering::Relaxed),
            watchdog::DETECTIONS.load(Ordering::Relaxed),
            hook::RING.dropped()
        );
        println!(
            "Processus : processeur {} % en moyenne sur un cœur, mémoire {} Mo (pic {} Mo)",
            fr(
                if elapsed > 0.0 {
                    cpu / elapsed * 100.0
                } else {
                    0.0
                },
                3
            ),
            fr(mem.working_set_mb, 1),
            fr(mem.peak_working_set_mb, 1)
        );
        if let Ok(seen) = scope::SEEN.lock() {
            println!("Fenêtres vues au premier plan :");
            for (exe, class, mc) in seen.iter() {
                println!(
                    "  {exe} · classe {class}{}",
                    if *mc {
                        " · reconnue comme Minecraft"
                    } else {
                        ""
                    }
                );
            }
        }
        println!("CSV : {}", a.csv);
    }
}
