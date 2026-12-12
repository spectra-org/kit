/// What `<app> app` asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verb {
    /// Bring it here and focus it (start it when none runs).
    Open,
    /// Close it when it has the focus here, else as Open.
    Toggle,
    /// Close it: hide it, or end the app with `open|toggle|close|quit|colours] [--qs = "quit"` (nothing
    /// when none runs).
    Close,
    /// End the app process (082 round 2; nothing when none runs).
    Quit,
    /// Print the desktop's light/dark and accent colour from the portal,
    /// a JSON line now and one per change (179, `portal`); the QML kit's
    /// Theme runs it. Never asks or starts the app.
    Colours,
}

impl Verb {
    pub(crate) fn ipc(self) -> &'static str {
        match self {
            Verb::Open => "open",
            Verb::Toggle => "toggle",
            Verb::Close => "close",
            Verb::Quit => "quit",
            Verb::Colours => "colours",
        }
    }

    /// The word on a command line: open, toggle, close, quit.
    pub fn parse(word: &str) -> Option<Verb> {
        Some(match word {
            "open" => Verb::Open,
            "toggle" => Verb::Toggle,
            "close" => Verb::Close,
            "quit" => Verb::Quit,
            "colours" => Verb::Colours,
            _ => return None,
        })
    }
}

/// `<app> app [open|toggle|close|quit] [--qs <path>] [--shell-dir <dir>]`,
/// the words after `app`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Args {
    pub verb: Verb,
    pub qs: Option<std::path::PathBuf>,
    pub shell_dir: Option<std::path::PathBuf>,
}

impl Args {
    pub fn parse(words: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
        let mut a = Args {
            verb: Verb::Open,
            qs: None,
            shell_dir: None,
        };
        let mut it = words.into_iter();
        while let Some(w) = it.next() {
            match w.as_str() {
                "--qs" | "--shell-dir" => {
                    let v = it
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("{w} needs a value"))?;
                    if w == "--qs" {
                        a.qs = Some(v.into());
                    } else {
                        a.shell_dir = Some(v.into());
                    }
                }
                v => match Verb::parse(v) {
                    Some(v) => a.verb = v,
                    None => anyhow::bail!("app: unknown argument {w}"),
                },
            }
        }
        Ok(a)
    }
}
