//! WebDAV request bodies and the `multistatus` reply, namespace-aware.

use std::collections::BTreeMap;

use quick_xml::NsReader;
use quick_xml::events::{BytesStart, Event};
use quick_xml::name::ResolveResult;

pub const DAV: &str = "DAV:";
pub const CALDAV: &str = "urn:ietf:params:xml:ns:caldav";
pub const CARDDAV: &str = "urn:ietf:params:xml:ns:carddav";
pub const CS: &str = "http://calendarserver.org/ns/";
pub const APPLE: &str = "http://apple.com/ns/ical/";
pub const OC: &str = "http://owncloud.org/ns";
pub const NC: &str = "http://nextcloud.com/ns";

/// One property of a response.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prop {
    /// Text directly inside, unescaped (whitespace kept; callers trim).
    pub text: String,
    /// `DAV:href` texts anywhere inside.
    pub hrefs: Vec<String>,
    /// Child elements as `{ns}local`.
    pub children: Vec<String>,
    /// `name` attributes of `comp` children (supported-calendar-component-set).
    pub comps: Vec<String>,
}

/// A `response`: its `href` and the properties found (status 200 only).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DavResponse {
    pub href: String,
    /// The response-level status, when the server gave one (deleted items).
    pub status: Option<u16>,
    pub props: BTreeMap<String, Prop>,
}

impl DavResponse {
    pub fn prop(&self, ns: &str, local: &str) -> Option<&Prop> {
        self.props.get(&key(ns, local))
    }

    pub fn text(&self, ns: &str, local: &str) -> Option<String> {
        self.prop(ns, local)
            .map(|p| p.text.trim().to_string())
            .filter(|t| !t.is_empty())
    }

    pub fn href_in(&self, ns: &str, local: &str) -> Option<String> {
        self.prop(ns, local)
            .and_then(|p| p.hrefs.first())
            .map(|h| h.trim().to_string())
    }
}

pub fn key(ns: &str, local: &str) -> String {
    format!("{{{ns}}}{local}")
}

/// The multistatus could not be read. Never carries the body's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XmlError;

fn name_of(ns: &ResolveResult, e: &BytesStart) -> String {
    let local = String::from_utf8_lossy(e.local_name().as_ref()).to_string();
    match ns {
        ResolveResult::Bound(n) => key(&String::from_utf8_lossy(n.as_ref()), &local),
        _ => key("", &local),
    }
}

fn status_code(line: &str) -> Option<u16> {
    // "HTTP/1.1 200 OK"
    line.split_whitespace().nth(1)?.parse().ok()
}

fn entity(name: &str) -> Option<char> {
    Some(match name {
        "lt" => '<',
        "gt" => '>',
        "amp" => '&',
        "quot" => '"',
        "apos" => '\'',
        _ => return None,
    })
}

/// Reads a `multistatus` body.
pub fn multistatus(body: &str) -> Result<Vec<DavResponse>, XmlError> {
    let mut r = NsReader::from_str(body);
    let mut out = Vec::new();
    // The element names from the root down.
    let mut path: Vec<String> = Vec::new();
    let mut cur: Option<DavResponse> = None;
    let mut stat_props: BTreeMap<String, Prop> = BTreeMap::new();
    let mut stat_code: Option<u16> = None;
    let mut prop: Option<(String, Prop)> = None;
    let mut text = String::new();
    let href = key(DAV, "href");
    loop {
        let (ns, ev) = r.read_resolved_event().map_err(|_| XmlError)?;
        match ev {
            Event::Start(ref e) | Event::Empty(ref e) => {
                let empty = matches!(ev, Event::Empty(_));
                let name = name_of(&ns, e);
                let parent = path.last().cloned().unwrap_or_default();
                text.clear();
                if name == key(DAV, "response") {
                    cur = Some(DavResponse::default());
                } else if name == key(DAV, "propstat") {
                    stat_props.clear();
                    stat_code = None;
                } else if parent == key(DAV, "prop") && cur.is_some() {
                    prop = Some((name.clone(), Prop::default()));
                } else if let Some((_, p)) = &mut prop {
                    p.children.push(name.clone());
                    if name == key(CALDAV, "comp")
                        && let Ok(Some(a)) = e.try_get_attribute("name")
                    {
                        p.comps
                            .push(String::from_utf8_lossy(&a.value).to_ascii_uppercase());
                    }
                }
                if empty {
                    // Closes at once: run the end logic.
                    end(
                        &name,
                        &path,
                        &mut cur,
                        &mut prop,
                        &mut stat_props,
                        &mut stat_code,
                        &mut out,
                        &text,
                    );
                } else {
                    path.push(name);
                }
            }
            Event::Text(t) => {
                text.push_str(&t.decode().map_err(|_| XmlError)?);
            }
            Event::CData(t) => {
                text.push_str(&t.decode().map_err(|_| XmlError)?);
            }
            Event::GeneralRef(g) => {
                let c = match g.resolve_char_ref().map_err(|_| XmlError)? {
                    Some(c) => c,
                    None => entity(&g.decode().map_err(|_| XmlError)?).ok_or(XmlError)?,
                };
                text.push(c);
            }
            Event::End(_) => {
                let name = path.pop().ok_or(XmlError)?;
                if name == href
                    && let Some((_, p)) = &mut prop
                {
                    p.hrefs.push(text.trim().to_string());
                }
                end(
                    &name,
                    &path,
                    &mut cur,
                    &mut prop,
                    &mut stat_props,
                    &mut stat_code,
                    &mut out,
                    &text,
                );
                if prop.is_none() {
                    text.clear();
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !path.is_empty() {
        return Err(XmlError);
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn end(
    name: &str,
    path: &[String],
    cur: &mut Option<DavResponse>,
    prop: &mut Option<(String, Prop)>,
    stat_props: &mut BTreeMap<String, Prop>,
    stat_code: &mut Option<u16>,
    out: &mut Vec<DavResponse>,
    text: &str,
) {
    let parent = path.last().map(String::as_str).unwrap_or("");
    let in_prop = parent == key(DAV, "prop");
    if in_prop && prop.as_ref().is_some_and(|(n, _)| n == name) {
        let (n, mut p) = prop.take().expect("checked");
        if p.children.is_empty() || !text.trim().is_empty() {
            p.text = text.to_string();
        }
        stat_props.insert(n, p);
    } else if prop.is_some() {
        // Inside a property: keep its text going.
    } else if name == key(DAV, "href") && parent == key(DAV, "response") {
        if let Some(c) = cur {
            c.href = text.trim().to_string();
        }
    } else if name == key(DAV, "status") {
        if parent == key(DAV, "propstat") {
            *stat_code = status_code(text);
        } else if parent == key(DAV, "response")
            && let Some(c) = cur
        {
            c.status = status_code(text);
        }
    } else if name == key(DAV, "propstat") {
        if let Some(c) = cur
            && matches!(*stat_code, Some(200..=299))
        {
            c.props.append(stat_props);
        }
        stat_props.clear();
    } else if name == key(DAV, "response")
        && let Some(c) = cur.take()
    {
        out.push(c);
    }
}

/// The `sync-token` of a sync-collection reply: the one directly in
/// `multistatus`, not a property of a response.
pub fn sync_token(body: &str) -> Option<String> {
    let mut r = NsReader::from_str(body);
    let mut path: Vec<String> = Vec::new();
    let mut text = String::new();
    let (ms, tok) = (key(DAV, "multistatus"), key(DAV, "sync-token"));
    loop {
        let (ns, ev) = r.read_resolved_event().ok()?;
        match ev {
            Event::Start(ref e) => {
                path.push(name_of(&ns, e));
                text.clear();
            }
            Event::Text(t) => text.push_str(&t.decode().ok()?),
            Event::End(_) => {
                let name = path.pop()?;
                if name == tok && path.last() == Some(&ms) {
                    return Some(text.trim().to_string()).filter(|t| !t.is_empty());
                }
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}

pub fn escape(s: &str) -> String {
    quick_xml::escape::escape(s).to_string()
}

pub const PROPFIND_PRINCIPAL: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:"><d:prop><d:current-user-principal/><d:resourcetype/></d:prop></d:propfind>"#;

/// A principal's display name (a shared collection's owner).
pub const PROPFIND_DISPLAYNAME: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:"><d:prop><d:displayname/></d:prop></d:propfind>"#;

#[cfg(test)]
mod tests;
