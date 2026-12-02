//! Running a sign-in for the app: on a thread of its own (a browser flow
//! waits minutes), its steps in a [`SignInView`] the service publishes, the
//! app's answers passed in; dropping the [`Run`] cancels it. [`keep`] puts
//! what it brought back where it belongs.

use std::path::Path;
use std::sync::Arc;

use spectra_rt::sync::mpsc::UnboundedSender;

use super::{FlowError, Form, Input, Io, LoginFlow, Purpose, SignedIn, Step};
use crate::secret::{SecretStore, store_all};
use crate::store::{self, Stored};
use crate::wire::SignInView;

/// A running sign-in.
pub struct Run {
    pub round: u64,
    pub view: SignInView,
    input: UnboundedSender<Input>,
}

impl Run {
    /// Passes the app's answer on; false when the sign-in has ended.
    pub fn answer(&self, i: Input) -> bool {
        self.input.send(i).is_ok()
    }

    /// A step of this run (from `start`'s `step`), into the view.
    pub fn on_step(&mut self, s: &Step) {
        self.view.apply(s);
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        let _ = self.input.send(Input::Cancel);
    }
}

/// Starts `flow` with `form`. `step(round, step)` gets every step (send it
/// to the service's loop, then `Run::on_step`), `done(round, outcome)` the
/// end. `round` tells this run from a later one.
pub fn start(
    flow: Arc<dyn LoginFlow>,
    form: Form,
    round: u64,
    step: impl Fn(u64, Step) + Send + Sync + 'static,
    done: impl FnOnce(u64, Result<SignedIn, FlowError>) + Send + 'static,
) -> Run {
    let view = SignInView {
        account: form.name.clone(),
        step: "checking".into(),
        ..Default::default()
    };
    let (mut io, input) = Io::new(move |s| step(round, s));
    std::thread::spawn(move || {
        let r = spectra_rt::block_on(async { flow.run(form, &mut io).await });
        done(round, r);
    });
    Run { round, view, input }
}

/// Keeps a sign-in's result: the secrets in the keyring (`<app>/<name>`),
/// and the account in the app's file: `add` a new one (its fields with what
/// the sign-in learned), else the learned fields onto the app's own account
/// of that name (a config account: nothing to write). An unlock keeps
/// nothing. Errors: `keyring`, `store`, `taken`, `bad_name`.
pub async fn keep(
    app: &str,
    file: &Path,
    secrets: &Arc<dyn SecretStore>,
    form: &Form,
    signed: &SignedIn,
    add: Option<Stored>,
) -> Result<(), &'static str> {
    if form.purpose == Purpose::Unlock {
        return Ok(());
    }
    if let Some(mut a) = add {
        // The name first: nothing reaches the keyring for a taken one.
        let s = store::read(file).map_err(|_| "store")?;
        if s.find(&a.name).is_some() {
            return Err("taken");
        }
        store_all(secrets, app, &a.name, &signed.secrets)
            .await
            .map_err(|_| "keyring")?;
        a.fields.extend(signed.fields.clone());
        return store::edit(file, |s| s.add(a)).map_err(|_| "store")?;
    }
    store_all(secrets, app, &form.name, &signed.secrets)
        .await
        .map_err(|_| "keyring")?;
    if !signed.fields.is_empty() {
        let name = form.name.clone();
        store::edit(file, |s| {
            s.update(&name, signed.fields.clone());
        })
        .map_err(|_| "store")?;
    }
    Ok(())
}
