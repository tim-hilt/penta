//! Benchmark for reading a large WebDAV listing (`make bench`; procedure and
//! results: docs/performance-benchmarks.md): the `PROPFIND` answer of a folder
//! of 5,000 files, as a server sends it.

use crate::webdav_protocol::{Exchange, HttpAnswer, Turn, WebDav};
use std::time::{Duration, Instant};

const FILES: usize = 5000;
const RUNS: usize = 5;

/// A `207` answer listing the folder and `FILES` files, with an ETag for
/// every other one and escaped characters in some names.
fn answer() -> HttpAnswer {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="utf-8"?><D:multistatus xmlns:D="DAV:">
<D:response><D:href>/dav/penta/Books/</D:href><D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>"#,
    );
    for i in 0..FILES {
        let identity = if i % 2 == 0 {
            format!(r#"<D:getetag>"{i:x}-5f3a"</D:getetag>"#)
        } else {
            String::new()
        };
        xml.push_str(&format!(
            r#"
<D:response><D:href>/dav/penta/Books/Caf%C3%A9%20{i}%20%26%20more.epub</D:href><D:propstat><D:prop><D:resourcetype/><D:getcontentlength>{}</D:getcontentlength><D:getlastmodified>Mon, 01 Jan 2024 10:00:00 GMT</D:getlastmodified>{identity}</D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>"#,
            100_000 + i
        ));
    }
    xml.push_str("</D:multistatus>");
    HttpAnswer {
        status: 207,
        body: xml.into_bytes(),
    }
}

#[test]
#[ignore = "measurement; run in release, see docs/performance-benchmarks.md"]
fn a_webdav_listing_of_5000_files_is_read() {
    let answer = answer();
    let dav = WebDav::new("https://host/dav", "u", "p", "Books").unwrap();
    let mut best = Duration::MAX;
    let mut listed = 0;
    for _ in 0..RUNS {
        let mut list = dav.list();
        list.start();
        let given = answer.clone();
        let start = Instant::now();
        let Turn::Done(blobs) = list.answer(given) else {
            panic!("the listing asks for more");
        };
        listed = blobs.unwrap().len();
        best = best.min(start.elapsed());
    }
    println!(
        "WebDAV listing of {FILES} files, {:.1} MB (best of {RUNS}): {best:?}",
        answer.body.len() as f64 / 1e6
    );
    assert_eq!(listed, FILES);
}
