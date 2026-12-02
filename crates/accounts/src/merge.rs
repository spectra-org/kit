//! Config and app merged: every account the config declares, managed
//! by it (its fields win and are locked), then the accounts the app owns.
//! An app account with a config twin (adopted, or added in the app and
//! declared later) is one account: the config's fields over the app's.
//! Removed from the config, an adopted account carries on as the app's.

use crate::model::{Account, Declared, Source};
use crate::store::Store;

/// The merged list: config accounts in the config's order, then the app's
/// in theirs.
pub fn merge(declared: &[Declared], store: &Store) -> Vec<Account> {
    let mut out: Vec<Account> = declared
        .iter()
        .map(|d| {
            let twin = store.find(&d.name);
            let mut fields = twin.map(|t| t.fields.clone()).unwrap_or_default();
            // The app's stored nulls say nothing either.
            fields.retain(|_, v| !v.is_null());
            fields.extend(d.fields.clone());
            let mut locked: Vec<String> = vec!["name".into(), "kind".into()];
            locked.extend(d.fields.keys().cloned());
            Account {
                name: d.name.clone(),
                kind: d.kind.clone(),
                fields,
                source: Source::Config,
                locked,
                adopted: twin.is_some_and(|t| t.adopted),
                prefs: store.accounts.get(&d.name).cloned().unwrap_or_default(),
            }
        })
        .collect();
    for a in &store.added {
        if declared.iter().any(|d| d.name == a.name) {
            continue;
        }
        let mut fields = a.fields.clone();
        fields.retain(|_, v| !v.is_null());
        out.push(Account {
            name: a.name.clone(),
            kind: a.kind.clone(),
            fields,
            source: Source::App,
            locked: Vec::new(),
            adopted: a.adopted,
            prefs: store.accounts.get(&a.name).cloned().unwrap_or_default(),
        });
    }
    out
}

#[cfg(test)]
mod tests;
