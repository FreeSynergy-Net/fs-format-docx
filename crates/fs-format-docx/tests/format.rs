//! The format as the object layer sees it: the rules every format keeps (`run_format`), the reading with its loss report, and that
//! it never writes.
//!
//! Pattern: Contract test – the kit of the released object layer plus the facts of this package.

mod support;

use fs_format_docx::{DocxText, LOSES, SHAPE, TEXT_MEDIA_TYPE};
use fs_kernel_formats::KindKey;
use fs_kernel_interfaces::module::{CommandFacts, Declaration};
use fs_kernel_interfaces::object::{
    CheckedName as _, CommandKey, Format, FormatProblem, KindName, Node, ReadLimits, run_format,
};
use support::docx_of;

fn declared() -> Declaration {
    Declaration::of(vec![
        CommandFacts::new(
            CommandKey::parse("document.create").unwrap(),
            KindName::parse("Document").unwrap(),
            "Create",
        )
        .for_import(),
    ])
    .expect("a declaration")
}

fn kind() -> KindKey {
    KindKey::parse(SHAPE).unwrap()
}

#[test]
fn the_rules_of_a_format_hold() {
    let report = run_format(
        &DocxText::default(),
        &docx_of("# Title\n\nSome *words*.\n"),
        b"this is not a docx file",
        &declared(),
    );
    assert!(report.failures().is_empty(), "{:?}", report.failures());
}

#[test]
fn a_document_reads_as_text_with_the_loss_report() {
    let data = docx_of("# Title\n\nSome words here.\n");
    let reading = DocxText::default()
        .read(&mut &data[..], &kind(), ReadLimits::new(1 << 20, 10))
        .unwrap();
    assert_eq!(reading.made.len(), 1);
    let text = |path: &str| {
        reading.made[0]
            .values
            .iter()
            .find(|v| v.path == path)
            .map(|v| v.text.clone())
    };
    assert_eq!(text("mediaType").as_deref(), Some(TEXT_MEDIA_TYPE));
    let content = text("content").unwrap();
    assert!(
        content.contains("Title") && content.contains("Some words here"),
        "{content}"
    );
    let said: Vec<&str> = reading.left_out.iter().map(|l| l.what.as_str()).collect();
    assert_eq!(
        said, LOSES,
        "the loss report names what the text model does not hold"
    );
}

#[test]
fn it_reads_only_and_refuses_a_foreign_kind_a_bound_and_a_foreign_file_with_their_words() {
    let format = DocxText::default();
    assert!(format.spec().reads && !format.spec().writes);
    assert_eq!(
        format
            .write(&Node::new(SHAPE, ""), &mut Vec::new())
            .unwrap_err(),
        FormatProblem::NotOffered
    );
    let data = docx_of("one\n");
    let other = KindKey::parse("model").unwrap();
    assert_eq!(
        format
            .read(&mut &data[..], &other, ReadLimits::new(1 << 20, 10))
            .unwrap_err(),
        FormatProblem::NotOffered
    );
    assert_eq!(
        format
            .read(&mut &data[..], &kind(), ReadLimits::new(10, 10))
            .unwrap_err(),
        FormatProblem::TooLarge
    );
    assert_eq!(
        format
            .read(
                &mut &b"plain text"[..],
                &kind(),
                ReadLimits::new(1 << 20, 10)
            )
            .unwrap_err(),
        FormatProblem::NotThisFormat
    );
}
