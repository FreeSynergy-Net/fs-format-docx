#![allow(dead_code)] // every test crate that includes this module uses a part of the builders
//! Builders for the DOCX containers the rows break: a real document made by the converter, and the same container with one thing
//! changed (a part added, a part dropped, the content types replaced).
//!
//! Pattern: Test Data Builder – every broken container is made from a sound one by one named change, so a row says what it breaks.

use std::io::{Cursor, Read, Write};

use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

/// A sound DOCX made from Markdown by the converter itself.
pub fn docx_of(markdown: &str) -> Vec<u8> {
    let doc = ferrodoc::parse(markdown.as_bytes(), ferrodoc::Format::Markdown).unwrap();
    ferrodoc::render(&doc, ferrodoc::Format::Docx).unwrap()
}

/// `data` with the parts `drop` taken out, the parts `put` (name, bytes) written (a part of that name is replaced) and added.
pub fn edited(data: &[u8], drop: &[&str], put: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipArchive::new(Cursor::new(data)).unwrap();
    let mut out = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).unwrap();
        let name = entry.name().to_owned();
        if drop.contains(&name.as_str()) || put.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        out.start_file(name, options).unwrap();
        out.write_all(&bytes).unwrap();
    }
    for (name, bytes) in put {
        out.start_file(*name, options).unwrap();
        out.write_all(bytes).unwrap();
    }
    out.finish().unwrap().into_inner()
}

/// The text of one part.
pub fn part(data: &[u8], name: &str) -> String {
    let mut zip = ZipArchive::new(Cursor::new(data)).unwrap();
    let mut text = String::new();
    zip.by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}
