use super::*;

const HOME: &str = r##"<?xml version="1.0"?>
<d:multistatus xmlns:d="DAV:" xmlns:cal="urn:ietf:params:xml:ns:caldav" xmlns:cs="http://calendarserver.org/ns/" xmlns:x1="http://apple.com/ns/ical/">
 <d:response>
  <d:href>/remote.php/dav/calendars/me/</d:href>
  <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>
 </d:response>
 <d:response>
  <d:href>/remote.php/dav/calendars/me/personal/</d:href>
  <d:propstat>
   <d:prop>
<d:resourcetype><d:collection/><cal:calendar/></d:resourcetype>
<d:displayname>Personal &amp; Work</d:displayname>
<x1:calendar-color>#0082C9FF</x1:calendar-color>
<cs:getctag>"ctag-1"</cs:getctag>
<d:sync-token>http://sabre.io/ns/sync/7</d:sync-token>
<cal:supported-calendar-component-set><cal:comp name="VEVENT"/><cal:comp name="VTODO"/></cal:supported-calendar-component-set>
   </d:prop>
   <d:status>HTTP/1.1 200 OK</d:status>
  </d:propstat>
  <d:propstat><d:prop><d:other/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat>
 </d:response>
</d:multistatus>"##;

#[test]
fn reads_calendar_list() {
    let r = multistatus(HOME).unwrap();
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].href, "/remote.php/dav/calendars/me/");
    assert_eq!(
        r[0].prop(DAV, "resourcetype").unwrap().children,
        vec![key(DAV, "collection")]
    );
    let c = &r[1];
    assert!(
        c.prop(DAV, "resourcetype")
            .unwrap()
            .children
            .contains(&key(CALDAV, "calendar"))
    );
    assert_eq!(c.text(DAV, "displayname").unwrap(), "Personal & Work");
    assert_eq!(c.text(APPLE, "calendar-color").unwrap(), "#0082C9FF");
    assert_eq!(c.text(CS, "getctag").unwrap(), "\"ctag-1\"");
    assert_eq!(
        c.text(DAV, "sync-token").unwrap(),
        "http://sabre.io/ns/sync/7"
    );
    assert_eq!(
        c.prop(CALDAV, "supported-calendar-component-set")
            .unwrap()
            .comps,
        vec!["VEVENT", "VTODO"]
    );
    assert!(c.prop(DAV, "other").is_none(), "404 propstat ignored");
}

#[test]
fn reads_hrefs_inside_props_and_default_namespaces() {
    let body = r#"<multistatus xmlns="DAV:"><response><href>/dav/</href><propstat><prop>
<current-user-principal><href>/dav/principals/me/</href></current-user-principal>
<C:calendar-home-set xmlns:C="urn:ietf:params:xml:ns:caldav"><href>/dav/calendars/me/</href></C:calendar-home-set>
</prop><status>HTTP/1.1 200 OK</status></propstat></response></multistatus>"#;
    let r = multistatus(body).unwrap();
    assert_eq!(r[0].href, "/dav/");
    assert_eq!(
        r[0].href_in(DAV, "current-user-principal").unwrap(),
        "/dav/principals/me/"
    );
    assert_eq!(
        r[0].href_in(CALDAV, "calendar-home-set").unwrap(),
        "/dav/calendars/me/"
    );
}

#[test]
fn reads_calendar_data_escaped_and_cdata() {
    let body = "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\">\
<d:response><d:href>/c/a.ics</d:href><d:propstat><d:prop><d:getetag>\"e1\"</d:getetag>\
<c:calendar-data>BEGIN:VCALENDAR\r\nSUMMARY:A &amp; B &#60;x&#x3E;\r\nEND:VCALENDAR\r\n</c:calendar-data>\
</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>\
<d:response><d:href>/c/b.ics</d:href><d:propstat><d:prop><d:getetag>\"e2\"</d:getetag>\
<c:calendar-data><![CDATA[BEGIN:VCALENDAR\nSUMMARY:<raw>\nEND:VCALENDAR]]></c:calendar-data>\
</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>\
<d:response><d:href>/c/gone.ics</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response>\
</d:multistatus>";
    let r = multistatus(body).unwrap();
    assert_eq!(r.len(), 3);
    assert_eq!(r[0].text(DAV, "getetag").unwrap(), "\"e1\"");
    assert_eq!(
        r[0].prop(CALDAV, "calendar-data").unwrap().text,
        "BEGIN:VCALENDAR\r\nSUMMARY:A & B <x>\r\nEND:VCALENDAR\r\n"
    );
    assert_eq!(
        r[1].prop(CALDAV, "calendar-data").unwrap().text,
        "BEGIN:VCALENDAR\nSUMMARY:<raw>\nEND:VCALENDAR"
    );
    assert_eq!(r[2].status, Some(404));
    assert!(r[2].props.is_empty());
}

#[test]
fn broken_xml_is_an_error() {
    assert_eq!(
        multistatus("<d:multistatus xmlns:d=\"DAV:\"><d:response>"),
        Err(XmlError)
    );
    assert_eq!(multistatus("<a></b>"), Err(XmlError));
}
