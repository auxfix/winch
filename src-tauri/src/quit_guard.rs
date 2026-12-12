//! Q-10's Rust half: the quit guard. The UI enables it once it can ask
//! ("Quit? 2 downloads will be paused and can be resumed next time."); with
//! the guard on, a window close with unfinished jobs is prevented and
//! `quitRequested { unfinished }` goes out on the `download-event` channel;
//! the UI then calls `confirm_quit`, which exits through the app's normal
//! exit path (children killed, queue saved). The guard is OFF by default —
//! behaviour is exactly the pre-guard exit path until the UI opts in, so
//! today's UI and its tests keep working.
//!
//! The decision itself is the pure [`decide`]; [`QuitGuard`] is its managed
//! flag, and the close-request interception lives in `lib.rs`'s run loop.

use std::sync::atomic::{AtomicBool, Ordering};

/// The pure Q-10 decision: with the guard enabled and unfinished jobs the
/// close is prevented and the UI asks; with none (or the guard off) the
/// window closes normally.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuitDecision {
    /// Close prevented; the UI shows the count and must call `confirm_quit`.
    Ask { unfinished: usize },
    /// Quit right away — the normal exit path runs (children killed, queue
    /// saved).
    Quit,
}

/// Q-10: unfinished > 0 → ask; 0 → quit. The guard OFF always quits,
/// whatever the queue holds — that is the pre-guard behaviour the current
/// UI (and its tests) rely on.
pub fn decide(guard_enabled: bool, unfinished: usize) -> QuitDecision {
    match guard_enabled {
        true if unfinished > 0 => QuitDecision::Ask { unfinished },
        _ => QuitDecision::Quit,
    }
}

/// Managed flag behind `set_quit_guard`. In-memory, not persisted: the
/// guard only matters while a window exists to enable it, and a fresh
/// start starts with the UI's own choice.
#[derive(Default)]
pub struct QuitGuard {
    enabled: AtomicBool,
}

impl QuitGuard {
    pub fn set(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::SeqCst);
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_off_quits_no_matter_what() {
        assert_eq!(decide(false, 0), QuitDecision::Quit);
        assert_eq!(decide(false, 2), QuitDecision::Quit, "guard off = today's behaviour");
    }

    #[test]
    fn the_default_is_off() {
        assert!(!QuitGuard::default().enabled(), "off until the UI enables it");
    }

    #[test]
    fn guard_on_with_unfinished_jobs_asks() {
        assert_eq!(decide(true, 2), QuitDecision::Ask { unfinished: 2 });
        assert_eq!(decide(true, 1), QuitDecision::Ask { unfinished: 1 });
    }

    #[test]
    fn guard_on_with_nothing_unfinished_quits() {
        assert_eq!(decide(true, 0), QuitDecision::Quit);
    }

    #[test]
    fn the_flag_round_trips() {
        let g = QuitGuard::default();
        assert!(!g.enabled());
        g.set(true);
        assert!(g.enabled());
        g.set(false);
        assert!(!g.enabled());
    }
}
