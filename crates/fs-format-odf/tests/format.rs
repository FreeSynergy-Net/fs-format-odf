//! The format as the object layer sees it: the rules every format keeps (`run_format`), the reading of what it wrote itself, the
//! loss report, and the refusals as words.
//!
//! Pattern: Contract test – the kit of the released object layer plus the facts of this package.

use fs_format_odf::{LOSES, OdfText, SHAPE, TEXT_MEDIA_TYPE};
use fs_kernel_formats::KindKey;
use fs_kernel_interfaces::module::{CommandFacts, Declaration};
use fs_kernel_interfaces::object::{
    CheckedName as _, CommandKey, Format, FormatProblem, KindName, Node, ReadLimits, run_format,
};

fn document(text: &str) -> Node {
    let mut node = Node::new(SHAPE, "");
    node.values.push(fs_kernel_interfaces::module::Value::new(
        "mediaType",
        TEXT_MEDIA_TYPE,
    ));
    node.values
        .push(fs_kernel_interfaces::module::Value::new("content", text));
    node
}

fn odt(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    OdfText::default().write(&document(text), &mut out).unwrap();
    out
}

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
        &OdfText::default(),
        &odt("# Title\n\nSome *words*.\n"),
        b"this is not an odt file",
        &declared(),
    );
    assert!(report.failures().is_empty(), "{:?}", report.failures());
}

#[test]
fn a_written_document_reads_back_as_text_with_the_loss_report() {
    let data = odt("# Title\n\nSome words here.\n");
    let reading = OdfText::default()
        .read(&mut &data[..], &kind(), ReadLimits::new(1 << 20, 10))
        .unwrap();
    assert_eq!(reading.made.len(), 1);
    let values = &reading.made[0].values;
    let text = |path: &str| {
        values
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
fn a_bound_and_a_foreign_kind_and_a_foreign_file_are_refused_with_their_words() {
    let data = odt("hello\n");
    let format = OdfText::default();
    assert_eq!(
        format
            .read(&mut &data[..], &kind(), ReadLimits::new(10, 10))
            .unwrap_err(),
        FormatProblem::TooLarge
    );
    assert_eq!(
        format
            .read(
                &mut &data[..],
                &KindKey::parse("note").unwrap(),
                ReadLimits::new(1 << 20, 10)
            )
            .unwrap_err(),
        FormatProblem::NotOffered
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
    let mut other = document("x");
    other.values[0].text = "text/html".into();
    assert_eq!(
        format.write(&other, &mut Vec::new()).unwrap_err(),
        FormatProblem::NotOffered
    );
}
