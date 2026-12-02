//! Asking on the terminal for a CLI: a secret without echo.

use std::io::{BufRead, IsTerminal, Write};

struct NoEcho {
    old: Option<rustix::termios::Termios>,
}

impl NoEcho {
    fn new() -> Self {
        let stdin = std::io::stdin();
        let old = rustix::termios::tcgetattr(&stdin).ok();
        if let Some(o) = &old {
            let mut t = o.clone();
            t.local_modes.remove(rustix::termios::LocalModes::ECHO);
            let _ = rustix::termios::tcsetattr(&stdin, rustix::termios::OptionalActions::Now, &t);
        }
        Self { old }
    }
}

impl Drop for NoEcho {
    fn drop(&mut self) {
        if let Some(o) = &self.old {
            let _ = rustix::termios::tcsetattr(
                std::io::stdin(),
                rustix::termios::OptionalActions::Now,
                o,
            );
        }
    }
}

/// Asks on stderr, reads a line from stdin (a terminal: without echo for
/// secrets; else piped in, one answer per line).
pub fn prompt(q: &str, secret: bool) -> std::io::Result<String> {
    let tty = std::io::stdin().is_terminal();
    if tty {
        eprint!("{q}");
        std::io::stderr().flush()?;
    }
    let guard = (tty && secret).then(NoEcho::new);
    let mut line = String::new();
    let n = std::io::stdin().lock().read_line(&mut line)?;
    drop(guard);
    if tty && secret {
        eprintln!();
    }
    if n == 0 {
        return Err(std::io::ErrorKind::UnexpectedEof.into());
    }
    Ok(line)
}
