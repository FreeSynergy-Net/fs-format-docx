//! The DOCX rules on top of the guard: the content types name the main part a Word document, every part is listed, no macros.
//!
//! Pattern: Contract test – a sound document made by the converter, then the same container with one thing broken.

mod support;

use fs_format_docx::{MAIN_CONTENT_TYPE, Refusal, check};
use fs_lib_archive_guard::{Limits, Refusal as Guard};
use support::{docx_of, edited, part};

fn limits() -> Limits {
    Limits::new(200, 100, 16 << 20)
}

fn sound() -> Vec<u8> {
    docx_of("# Title\n\nSome *words* here.\n")
}

#[test]
fn a_sound_document_passes() {
    let inventory = check(&sound(), &limits()).unwrap();
    assert!(!inventory.pictures && !inventory.objects);
}

#[test]
fn a_container_without_content_types_or_with_another_main_type_is_no_docx() {
    let no_types = edited(&sound(), &["[Content_Types].xml"], &[]);
    assert_eq!(check(&no_types, &limits()), Err(Refusal::NotDocx));
    let types = part(&sound(), "[Content_Types].xml");
    let macro_enabled = types.replace(
        MAIN_CONTENT_TYPE,
        "application/vnd.ms-word.document.macroEnabled.main+xml",
    );
    assert_ne!(
        types, macro_enabled,
        "the sound package names the main type"
    );
    let docm = edited(
        &sound(),
        &[],
        &[("[Content_Types].xml", macro_enabled.as_bytes())],
    );
    assert_eq!(check(&docm, &limits()), Err(Refusal::NotDocx));
    let broken = edited(
        &sound(),
        &[],
        &[("[Content_Types].xml", b"<Types><Default Extension=")],
    );
    assert_eq!(check(&broken, &limits()), Err(Refusal::NotDocx));
}

#[test]
fn a_part_that_the_content_types_do_not_list_is_refused() {
    let extra = edited(&sound(), &[], &[("word/evil.dat", b"payload")]);
    assert_eq!(check(&extra, &limits()), Err(Refusal::UnlistedPart));
    let no_extension = edited(&sound(), &[], &[("word/README", b"payload")]);
    assert_eq!(check(&no_extension, &limits()), Err(Refusal::UnlistedPart));
}

#[test]
fn a_part_is_listed_by_its_override_or_by_the_default_of_its_extension_in_any_case() {
    let types = part(&sound(), "[Content_Types].xml");
    let listed = types.replace(
        "</Types>",
        "<Default Extension=\"DAT\" ContentType=\"application/x-data\"/><Override PartName=\"/word/odd\" ContentType=\"application/x-odd\"/></Types>",
    );
    let data = edited(
        &sound(),
        &[],
        &[
            ("[Content_Types].xml", listed.as_bytes()),
            ("word/a.dat", b"1"),
            ("word/odd", b"2"),
        ],
    );
    assert!(check(&data, &limits()).is_ok());
}

#[test]
fn a_type_value_with_an_entity_is_refused_as_no_docx() {
    let types = part(&sound(), "[Content_Types].xml");
    let tricky = types.replace(
        "</Types>",
        "<Default Extension=\"x\" ContentType=\"a&amp;b\"/></Types>",
    );
    let data = edited(&sound(), &[], &[("[Content_Types].xml", tricky.as_bytes())]);
    assert_eq!(check(&data, &limits()), Err(Refusal::NotDocx));
}

#[test]
fn a_macro_project_is_refused_whatever_the_types_say() {
    let types = part(&sound(), "[Content_Types].xml");
    let listed = types.replace(
        "</Types>",
        "<Default Extension=\"bin\" ContentType=\"application/vnd.ms-office.vbaProject\"/></Types>",
    );
    let data = edited(
        &sound(),
        &[],
        &[
            ("[Content_Types].xml", listed.as_bytes()),
            ("word/vbaProject.bin", b"macro"),
        ],
    );
    assert_eq!(check(&data, &limits()), Err(Refusal::Macros));
}

#[test]
fn a_macro_type_is_refused_by_the_type_whatever_the_part_is_called() {
    let types = part(&sound(), "[Content_Types].xml");
    for kind in [
        "application/vnd.ms-office.vbaProject",
        "application/vnd.ms-word.document.macroEnabled.12",
        "application/vnd.ms-office.activeX+xml",
    ] {
        let listed = types.replace(
            "</Types>",
            &format!("<Default Extension=\"dat\" ContentType=\"{kind}\"/></Types>"),
        );
        let data = edited(
            &sound(),
            &[],
            &[
                ("[Content_Types].xml", listed.as_bytes()),
                ("word/innocent.dat", b"x"),
            ],
        );
        assert_eq!(check(&data, &limits()), Err(Refusal::Macros), "{kind}");
    }
}

#[test]
fn an_activex_part_and_an_imported_chunk_are_refused() {
    let types = part(&sound(), "[Content_Types].xml");
    let listed = types.replace(
        "</Types>",
        "<Default Extension=\"dat\" ContentType=\"application/x-data\"/></Types>",
    );
    let with = |name: &str| {
        edited(
            &sound(),
            &[],
            &[("[Content_Types].xml", listed.as_bytes()), (name, b"x")],
        )
    };
    assert_eq!(
        check(&with("word/activeX/activeX1.dat"), &limits()),
        Err(Refusal::Macros)
    );
    assert_eq!(
        check(&with("word/afchunk.dat"), &limits()),
        Err(Refusal::EmbeddedContent)
    );
    let rels = b"<Relationships><Relationship Id=\"r\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/aFChunk\" Target=\"x\"/></Relationships>";
    let data = edited(&sound(), &[], &[("word/_rels/document.xml.rels", rels)]);
    assert_eq!(check(&data, &limits()), Err(Refusal::EmbeddedContent));
}

#[test]
fn two_parts_that_differ_only_in_case_are_one_name_and_refused() {
    let data = edited(
        &sound(),
        &[],
        &[("word/Doc.XML", b"<a/>"), ("word/doc.xml", b"<b/>")],
    );
    assert_eq!(
        check(&data, &limits()),
        Err(Refusal::Guard(Guard::DuplicateName))
    );
}

#[test]
fn an_external_relationship_is_reported_not_followed() {
    let rels = b"<Relationships><Relationship Id=\"r1\" Type=\"x\" Target=\"http://example.org/\" TargetMode=\"External\"/></Relationships>";
    let data = edited(&sound(), &[], &[("word/_rels/document.xml.rels", rels)]);
    assert!(check(&data, &limits()).unwrap().external);
    assert!(!check(&sound(), &limits()).unwrap().external);
}

#[test]
fn the_rules_of_the_guard_hold_for_a_docx_too() {
    let nested = edited(&sound(), &[], &[("word/inner.docx", b"x")]);
    assert_eq!(
        check(&nested, &limits()),
        Err(Refusal::Guard(Guard::NestedArchive))
    );
    let outside = edited(&sound(), &[], &[("../evil.xml", b"<x/>")]);
    assert_eq!(
        check(&outside, &limits()),
        Err(Refusal::Guard(Guard::PathOutside))
    );
    let doctype = edited(
        &sound(),
        &[],
        &[("word/doctype.xml", b"<!DOCTYPE x [<!ENTITY a 'b'>]><x/>")],
    );
    assert_eq!(
        check(&doctype, &limits()),
        Err(Refusal::Guard(Guard::XmlDeclaration))
    );
    assert_eq!(
        check(b"not a zip", &limits()),
        Err(Refusal::Guard(Guard::NotZip))
    );
}

#[test]
fn every_refusal_is_a_word_and_the_bounds_are_too_large_not_broken() {
    use fs_kernel_interfaces::object::FormatProblem;
    assert_eq!(Refusal::UnlistedPart.code(), "docx-unlisted-part");
    assert_eq!(Refusal::Guard(Guard::BombRatio).code(), "docx-bomb-ratio");
    assert_eq!(
        Refusal::Guard(Guard::TooManyEntries).problem(),
        FormatProblem::TooLarge
    );
    assert_eq!(Refusal::NotDocx.problem(), FormatProblem::NotThisFormat);
    assert_eq!(
        Refusal::Macros.problem(),
        FormatProblem::Broken("docx-macros".into())
    );
}
