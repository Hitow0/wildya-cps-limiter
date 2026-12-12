//! Cycle de vie de l'entrée avec un vrai hook souris : démarrage, réglages, remise à zéro, arrêt,
//! redémarrage. Aucun clic n'est simulé : le test ne touche pas à la souris.
#![cfg(windows)]
#![allow(clippy::expect_used)]

use std::time::{Duration, Instant};

use win_input::{Input, Scope, ScopeRules, Settings, StartError};

fn wait_for(mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

#[test]
fn start_reset_stop_and_restart() {
    let settings = Settings::default();
    let input = Input::start(&settings, ScopeRules::default()).expect("démarrage");
    assert!(matches!(
        Input::start(&settings, ScopeRules::default()),
        Err(StartError::AlreadyRunning)
    ));
    let health = input.health();
    assert!(!health.hook_failed);
    assert!(health.watchdog, "chien de garde absent");
    assert!(health.resume_reset, "sortie de veille non abonnée");
    assert_eq!(health.reinstalls, 0);

    input.set_settings(&Settings {
        scope: Scope::Global,
        ..settings
    });
    input.reset();
    assert!(
        wait_for(|| input.health().resets == 1),
        "remise à zéro non traitée par le thread du hook"
    );
    input.stop();

    // Arrêt propre : on peut redémarrer, et les compteurs repartent de zéro.
    let again = Input::start(&settings, ScopeRules::default()).expect("redémarrage");
    assert_eq!(again.health().resets, 0);
    drop(again);
    Input::start(&settings, ScopeRules::default())
        .expect("redémarrage après destruction")
        .stop();
}
