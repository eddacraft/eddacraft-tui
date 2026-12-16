use std::io;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use crossterm::execute;
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};

use crate::shared_mode::SharedMode;

/// Live [`TerminalGuard`]s in this process. Raw mode and the alternate screen
/// belong to the process, so only the first guard enters them and only the
/// last one restores them (GH #6557).
static TERMINAL: SharedMode = SharedMode::new();

/// A second leave on xterm or VTE moves the cursor back above the panic
/// message (GH #8376). Serialise the flag and screen writes under stdout's
/// re-entrant lock so the panic hook and guard teardown cannot both leave.
static ON_ALTERNATE_SCREEN: AtomicBool = AtomicBool::new(false);

/// Best-effort terminal restoration for raw-mode / alternate-screen sessions.
///
/// Repeated restores skip the alternate screen once it has been left
/// successfully, but still try to disable raw mode.
///
/// Restoring here does not end any live [`TerminalGuard`]; the next
/// [`TerminalGuard::enter`] enters raw mode and the alternate screen again,
/// even while an outer guard survives (for example across a caught panic).
pub fn restore_terminal() {
    let _ = leave_alternate_screen_once();
    let _ = terminal::disable_raw_mode();
    // After the restore, so an acquire that raced it still sees the mark.
    TERMINAL.mark_forced_off();
}

fn install_panic_hook() {
    static INSTALLED: OnceLock<()> = OnceLock::new();
    INSTALLED.get_or_init(|| {
        let previous_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_terminal();
            previous_hook(info);
        }));
    });
}

/// RAII guard for an interactive terminal session.
///
/// [`enter`](Self::enter) enables raw mode and the alternate screen. `Drop`
/// restores both as a best effort, including during unwinding panic. Use
/// [`leave`](Self::leave) when callers want restoration errors surfaced.
///
/// # Nesting
///
/// Raw mode and the alternate screen belong to the process, so guards may
/// overlap: a nested surface, or guards on several threads. Every live guard
/// shares one session. The first guard enters it, and the terminal is
/// restored only when the last live guard leaves or drops; leaving or
/// dropping any other guard changes nothing on the terminal. The panic hook
/// and [`restore_terminal`] still restore the terminal unconditionally; the
/// next guard to enter after that enters the session again.
pub struct TerminalGuard {
    active: bool,
}

impl TerminalGuard {
    /// Enable raw mode and enter the alternate screen, or join the session
    /// another live guard already entered.
    ///
    /// # Errors
    ///
    /// Returns the error from enabling raw mode or entering the alternate
    /// screen. A failed entry is rolled back and leaves no guard counted.
    pub fn enter() -> io::Result<Self> {
        install_panic_hook();
        TERMINAL.acquire(enter_session)?;
        Ok(Self { active: true })
    }

    /// Disarm the drop guard, restoring the terminal when this is the last
    /// live guard.
    ///
    /// # Errors
    ///
    /// Returns the error from leaving the alternate screen or disabling raw
    /// mode. The guard is still released: the restore is retried best effort
    /// before this returns, so no other guard can join a half-restored
    /// session.
    pub fn leave(mut self) -> io::Result<()> {
        self.disarm_and_restore()
    }

    fn disarm_and_restore(&mut self) -> io::Result<()> {
        if !self.active {
            return Ok(());
        }

        self.active = false;
        TERMINAL.release(leave_session, restore_terminal)
    }
}

fn enter_session() -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout().lock();
    // Even a failed write may have reached the terminal.
    ON_ALTERNATE_SCREEN.store(true, Ordering::SeqCst);
    if let Err(error) = execute!(stdout, EnterAlternateScreen) {
        let _ = terminal::disable_raw_mode();
        return Err(error);
    }
    Ok(())
}

fn leave_session() -> io::Result<()> {
    leave_alternate_screen_once()?;
    terminal::disable_raw_mode()
}

fn leave_alternate_screen_once() -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    leave_alternate_screen(&ON_ALTERNATE_SCREEN, || {
        execute!(stdout, LeaveAlternateScreen)
    })
}

fn leave_alternate_screen(
    on_alternate: &AtomicBool,
    leave: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    if on_alternate.load(Ordering::SeqCst) {
        leave()?;
        on_alternate.store(false, Ordering::SeqCst);
    }
    Ok(())
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        if self.active {
            TERMINAL.release_best_effort(restore_terminal);
            self.active = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_restore_then_drop_leaves_once() -> io::Result<()> {
        let on_alternate = AtomicBool::new(true);
        let mut leaves = 0;
        let mut leave = || {
            leaves += 1;
            Ok(())
        };
        leave_alternate_screen(&on_alternate, &mut leave)?;
        assert!(!on_alternate.load(Ordering::SeqCst));
        leave_alternate_screen(&on_alternate, leave)?;
        assert_eq!(leaves, 1);
        Ok(())
    }

    #[test]
    fn failed_leave_is_retried_on_next_restore() -> io::Result<()> {
        let on_alternate = AtomicBool::new(true);
        let failed =
            leave_alternate_screen(&on_alternate, || Err(io::Error::other("leave failed")));
        assert!(failed.is_err());

        let mut retried = false;
        leave_alternate_screen(&on_alternate, || {
            retried = true;
            Ok(())
        })?;
        assert!(retried);
        assert!(!on_alternate.load(Ordering::SeqCst));
        Ok(())
    }
}
