//! The bytes this package writes are an ODF 1.3 text document: the package layout of the standard (the `mimetype` entry first and
//! stored, the manifest and the content part both name version 1.3).
//!
//! Pattern: Contract test – the written archive is opened with an independent reader (`zip`), not with the package's own reader.

use std::io::Read as _;

use fs_format_odf::{OdfText, SHAPE, TEXT_MEDIA_TYPE};
use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::{Format as _, Node};

const ODT_MIME: &str = "application/vnd.oasis.opendocument.text";

fn written(text: &str) -> Vec<u8> {
    let mut node = Node::new(SHAPE, "");
    node.values.push(Value::new("mediaType", TEXT_MEDIA_TYPE));
    node.values.push(Value::new("content", text));
    let mut out = Vec::new();
    OdfText::default().write(&node, &mut out).unwrap();
    out
}

fn entry(archive: &mut zip::ZipArchive<std::io::Cursor<Vec<u8>>>, name: &str) -> String {
    let mut text = String::new();
    archive
        .by_name(name)
        .unwrap_or_else(|_| panic!("the archive has no entry {name}"))
        .read_to_string(&mut text)
        .unwrap();
    text
}

#[test]
fn the_mimetype_entry_comes_first_stored_and_names_the_text_type() {
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(written("# Title\n\nA line."))).unwrap();
    let first = archive.by_index(0).unwrap();
    assert_eq!(first.name(), "mimetype");
    assert_eq!(first.compression(), zip::CompressionMethod::Stored);
    drop(first);
    assert_eq!(entry(&mut archive, "mimetype"), ODT_MIME);
}

#[test]
fn the_manifest_and_the_content_part_name_version_one_point_three() {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(written("one\n\ntwo"))).unwrap();
    let manifest = entry(&mut archive, "META-INF/manifest.xml");
    assert!(manifest.contains(r#"manifest:version="1.3""#), "{manifest}");
    assert!(manifest.contains(ODT_MIME), "{manifest}");
    let content = entry(&mut archive, "content.xml");
    assert!(content.contains(r#"office:version="1.3""#), "{content}");
}
