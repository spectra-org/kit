//! URLs and principal references as DAV servers give them: hrefs resolved
//! against the URL that answered, only within one origin.

/// `scheme://host[:port]` of an absolute URL.
pub fn origin(url: &str) -> Option<&str> {
    let (scheme, rest) = url.split_once("://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    Some(&url[..scheme.len() + 3 + end])
}

/// `href` (absolute, absolute-path or relative) against `base`; `None` for
/// another origin.
pub fn resolve(base: &str, href: &str) -> Option<String> {
    let o = origin(base)?;
    let abs = if href.contains("://") {
        href.to_string()
    } else if let Some(rest) = href.strip_prefix("//") {
        // A network-path reference names a host.
        format!("{}{rest}", &o[..o.find("//")? + 2])
    } else if href.starts_with('/') {
        format!("{o}{href}")
    } else {
        let path_end = base
            .rfind('/')
            .filter(|i| *i >= o.len())
            .unwrap_or(base.len());
        let dir = &base[..path_end];
        format!("{dir}/{href}")
    };
    (origin(&abs)? == o).then_some(abs)
}

/// The last part of a URL's path (a collection's id).
pub fn last_segment(url: &str) -> String {
    url.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string()
}

/// A principal reference's path for comparing: no scheme, host,
/// `principal:` prefix or outer slashes.
fn principal_path(p: &str) -> &str {
    let p = p.trim();
    let p = p.strip_prefix("principal:").unwrap_or(p);
    let p = match p.split_once("://") {
        Some((_, rest)) => rest.find('/').map_or("", |i| &rest[i..]),
        None => p,
    };
    p.trim_matches('/')
}

/// Whether two principal references name the same principal.
/// Nextcloud's `oc:owner-principal` is relative to its DAV root
/// (`principals/users/me`) while `current-user-principal` is an absolute
/// path, so one may end the other on a `/` boundary.
pub fn same_principal(a: &str, b: &str) -> bool {
    let (a, b) = (principal_path(a), principal_path(b));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let tail = |long: &str, short: &str| {
        long.strip_suffix(short)
            .is_some_and(|head| head.ends_with('/'))
    };
    a == b || tail(a, b) || tail(b, a)
}

/// An absolute URL for the principal `owner`, against the user's own
/// principal URL `me`; `None` for another origin.
pub fn principal_url(me: &str, owner: &str) -> Option<String> {
    let owner = owner.trim();
    let owner = owner.strip_prefix("principal:").unwrap_or(owner);
    if owner.contains("://") || owner.starts_with('/') {
        return resolve(me, owner);
    }
    // Relative to the DAV root: the part of `me` before `principals/`.
    let root = me.find("/principals/").map_or_else(
        || origin(me).map(|o| format!("{o}/")),
        |i| Some(me[..=i].to_string()),
    )?;
    // Principals are collections: Nextcloud names them with a slash.
    let slash = if owner.ends_with('/') { "" } else { "/" };
    resolve(me, &format!("{root}{owner}{slash}"))
}
