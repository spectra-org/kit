//! Keeping a sign-in as the shared account ([`crate::shared`]): when the
//! user lets the other apps use it ("Let my other apps use this account"),
//! the secret goes to the keyring once (`spectra/<shared name>`), the
//! account to the shared file, and the app's own account only names it.
//! [`use_shared`] adds an app account that uses an existing shared one
//! ("Use your Nextcloud account"): no sign-in, nothing in the keyring.

use std::path::Path;
use std::sync::Arc;

use super::{Form, Purpose, SignedIn};
use crate::model::SHARED;
use crate::secret::{SecretStore, store_all};
use crate::shared::{self, Shared, SharedFile};
use crate::store::{self, Stored};

/// The shared account this sign-in fills: the one of the same kind, server
/// and user (signing in again), else a new name of the kind.
fn shared_name(file: &SharedFile, kind: &str, url: &str, user: &str) -> String {
    let url = url.trim_end_matches('/');
    file.accounts
        .iter()
        .find(|a| a.kind == kind && a.url == url && a.user == user)
        .map(|a| a.name.clone())
        .unwrap_or_else(|| file.free_name(kind))
}

/// Keeps a sign-in as the shared account: its secrets under
/// `spectra/<shared>`, the account in `shared_file` (server: the learned
/// `url`, else the form's; `username`, `display_name`), and `add` (a new
/// app account; `None`: signing in again) in `app_file` naming it, with the
/// fields learned. Returns the shared account's name. Errors: `taken`,
/// `bad_name`, `no_user`, `keyring`, `store`.
pub async fn keep_shared(
    app_file: &Path,
    shared_file: &Path,
    secrets: &Arc<dyn SecretStore>,
    form: &Form,
    signed: &SignedIn,
    add: Option<Stored>,
) -> Result<String, &'static str> {
    if form.purpose == Purpose::Unlock {
        return Err("store");
    }
    let learned = |k: &str| signed.fields.get(k).and_then(|v| v.as_str());
    let url = learned("url").or(form.field("url")).unwrap_or_default();
    let user = learned("username").ok_or("no_user")?;
    if let Some(a) = &add {
        // The app's name first: nothing is kept for a taken one.
        let s = store::read(app_file).map_err(|_| "store")?;
        if s.find(&a.name).is_some() {
            return Err("taken");
        }
        if !store::valid_name(&a.name) {
            return Err("bad_name");
        }
    }
    let sf = shared::read(shared_file).map_err(|_| "store")?;
    let name = shared_name(&sf, &form.kind, url, user);
    store_all(secrets, shared::KEYRING_APP, &name, &signed.secrets)
        .await
        .map_err(|_| "keyring")?;
    let mut a = Shared::new(&name, &form.kind, url, user);
    a.display_name = learned("display_name").unwrap_or_default().into();
    shared::edit(shared_file, |s| s.put(a)).map_err(|_| "store")??;
    if let Some(mut a) = add {
        a.fields.extend(signed.fields.clone());
        a.fields.insert(SHARED.into(), name.clone().into());
        store::edit(app_file, |s| s.add(a)).map_err(|_| "store")??;
    }
    Ok(name)
}

/// Adds `add` to the app as an account using the shared `name`: no sign-in.
/// Errors: `no_shared`, `taken`, `bad_name`, `store`.
pub fn use_shared(
    app_file: &Path,
    shared_file: &Path,
    mut add: Stored,
    name: &str,
) -> Result<(), &'static str> {
    let sf = shared::read(shared_file).map_err(|_| "store")?;
    if sf.find(name).is_none() {
        return Err("no_shared");
    }
    add.fields.insert(SHARED.into(), name.into());
    store::edit(app_file, |s| s.add(add)).map_err(|_| "store")?
}

#[cfg(test)]
mod tests;
