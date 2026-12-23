//! The archive check: every bound and rule refuses with its word, and what is fine passes.
//!
//! Pattern: Contract test – small zip archives built in memory.

use std::io::Write;

use fs_format_odf::Refusal;
use fs_format_odf::archive::{TEXT_MIMETYPE, check};
use fs_lib_archive_guard::{Limits, Refusal as Guard};
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

fn zip_of(parts: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut zip = ZipWriter::new(std::io::Cursor::new(&mut out));
    for (name, bytes) in parts {
        let method = if *name == "mimetype" {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        zip.start_file(
            *name,
            SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
    out
}

fn ok_parts<'a>(extra: &[(&'a str, &'a [u8])]) -> Vec<(&'a str, &'a [u8])> {
    let mut parts: Vec<(&str, &[u8])> = vec![
        ("mimetype", TEXT_MIMETYPE.as_bytes()),
        ("content.xml", b"<office:document-content/>"),
    ];
    parts.extend_from_slice(extra);
    parts
}

fn limits() -> Limits {
    Limits::new(100, 100, 1024 * 1024)
}

#[test]
fn a_plain_text_document_passes_and_pictures_are_noticed() {
    let plain = check(&zip_of(&ok_parts(&[])), &limits()).unwrap();
    assert!(!plain.pictures && !plain.objects);
    let with = check(
        &zip_of(&ok_parts(&[
            ("Pictures/a.png", b"x"),
            ("Object 1/content.xml", b"y"),
        ])),
        &limits(),
    )
    .unwrap();
    assert!(with.pictures && with.objects);
}

#[test]
fn garbage_is_no_zip_and_another_mimetype_is_no_text_document() {
    assert_eq!(
        check(b"not a zip", &limits()),
        Err(Refusal::Guard(Guard::NotZip))
    );
    let other = zip_of(&[(
        "mimetype",
        b"application/vnd.oasis.opendocument.spreadsheet",
    )]);
    assert_eq!(check(&other, &limits()), Err(Refusal::NotOdfText));
    let none = zip_of(&[("content.xml", b"<a/>")]);
    assert_eq!(check(&none, &limits()), Err(Refusal::NotOdfText));
}

#[test]
fn too_many_entries_are_refused() {
    let few = Limits::new(2, 100, 1024 * 1024);
    let data = zip_of(&ok_parts(&[("a.xml", b"<a/>")]));
    assert_eq!(
        check(&data, &few),
        Err(Refusal::Guard(Guard::TooManyEntries))
    );
}

#[test]
fn a_name_that_leaves_the_archive_is_refused() {
    for name in ["../evil.xml", "/etc/passwd", "a/../../b", "a\\b"] {
        let data = zip_of(&ok_parts(&[(name, b"x")]));
        assert_eq!(
            check(&data, &limits()),
            Err(Refusal::Guard(Guard::PathOutside)),
            "{name}"
        );
    }
}

#[test]
fn an_archive_inside_the_archive_is_refused() {
    for name in ["inner.zip", "Objects/doc.ODT", "x.jar"] {
        let data = zip_of(&ok_parts(&[(name, b"PK")]));
        assert_eq!(
            check(&data, &limits()),
            Err(Refusal::Guard(Guard::NestedArchive)),
            "{name}"
        );
    }
}

#[test]
fn a_document_type_or_an_entity_is_refused_in_any_xml_part() {
    for xml in [
        &b"<!DOCTYPE a [ <!ENTITY x \"y\"> ]><a/>"[..],
        &b"<?xml version=\"1.0\"?><!doctype a><a/>"[..],
        &b"<a><!ENTITY x SYSTEM \"file:///etc/passwd\"></a>"[..],
    ] {
        let data = zip_of(&[
            ("mimetype", TEXT_MIMETYPE.as_bytes()),
            ("styles.xml", xml),
            ("content.xml", b"<a/>"),
        ]);
        assert_eq!(
            check(&data, &limits()),
            Err(Refusal::Guard(Guard::XmlDeclaration))
        );
    }
}

#[test]
fn a_zip_bomb_and_a_too_large_unpacking_are_refused() {
    let zeros = vec![0_u8; 2 * 1024 * 1024];
    let bomb = zip_of(&ok_parts(&[("big.bin", &zeros)]));
    let wide = Limits::new(100, 100, 64 * 1024 * 1024);
    assert_eq!(check(&bomb, &wide), Err(Refusal::Guard(Guard::BombRatio)));
    let noisy: Vec<u8> = (0..4096_u32)
        .map(|i| u8::try_from(i * 7919 % 251).unwrap())
        .collect();
    let large = zip_of(&ok_parts(&[("big.bin", &noisy)]));
    let small = Limits::new(100, 100, 1024);
    assert_eq!(
        check(&large, &small),
        Err(Refusal::Guard(Guard::TooLargeUnpacked))
    );
}

#[test]
fn every_refusal_is_a_word_and_the_bounds_are_too_large_not_broken() {
    use fs_kernel_interfaces::object::FormatProblem;
    assert_eq!(Refusal::Guard(Guard::BombRatio).code(), "odf-bomb-ratio");
    assert_eq!(Refusal::NotOdfText.code(), "odf-not-text");
    assert_eq!(
        Refusal::Guard(Guard::TooManyEntries).problem(),
        FormatProblem::TooLarge
    );
    assert_eq!(
        Refusal::Guard(Guard::NotZip).problem(),
        FormatProblem::NotThisFormat
    );
    assert_eq!(
        Refusal::Guard(Guard::XmlDeclaration).problem(),
        FormatProblem::Broken("odf-xml-declaration".into())
    );
}

/// The position of the last occurrence of `needle` in `hay`.
fn last(hay: &[u8], needle: &[u8]) -> usize {
    hay.windows(needle.len())
        .rposition(|w| w == needle)
        .expect("the name stands in the archive")
}

#[test]
fn a_lying_size_in_the_central_directory_is_refused() {
    let noisy: Vec<u8> = (0..5000_u32)
        .map(|i| u8::try_from(i * 7919 % 251).unwrap())
        .collect();
    let mut data = zip_of(&ok_parts(&[("big.bin", &noisy)]));
    // the central header of `big.bin`: signature, then the uncompressed size at offset 24 of the header
    let at = last(&data, b"PK\x01\x02");
    let name_at = last(&data, b"big.bin");
    assert!(at < name_at);
    data[at + 24..at + 28].copy_from_slice(&100_u32.to_le_bytes());
    assert_eq!(
        check(&data, &limits()),
        Err(Refusal::Guard(Guard::SizeLies))
    );
}

#[test]
fn two_entries_with_one_name_are_refused() {
    let mut data = zip_of(&ok_parts(&[("a.xml", b"<a/>"), ("b.xml", b"<b/>")]));
    while let Some(at) = data.windows(5).position(|w| w == b"b.xml") {
        data[at] = b'a';
    }
    assert_eq!(
        check(&data, &limits()),
        Err(Refusal::Guard(Guard::DuplicateName))
    );
}

#[test]
fn a_name_that_differs_between_the_two_headers_is_refused() {
    let mut data = zip_of(&ok_parts(&[("b.xml", b"<b/>")]));
    let central = last(&data, b"b.xml");
    data[central] = b'c';
    assert_eq!(
        check(&data, &limits()),
        Err(Refusal::Guard(Guard::NameMismatch))
    );
}

#[test]
fn a_utf16_part_and_a_doctype_in_the_manifest_are_refused() {
    let utf16: Vec<u8> = "<!DOCTYPE a>"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let data = zip_of(&ok_parts(&[("content2.xml", &utf16)]));
    assert_eq!(
        check(&data, &limits()),
        Err(Refusal::Guard(Guard::XmlNotUtf8))
    );
    let latin = zip_of(&ok_parts(&[("a.xml", &[b'<', b'a', 0xe9, b'/', b'>'])]));
    assert_eq!(
        check(&latin, &limits()),
        Err(Refusal::Guard(Guard::XmlNotUtf8))
    );
    let manifest = zip_of(&ok_parts(&[("META-INF/manifest.xml", b"<!DOCTYPE m><m/>")]));
    assert_eq!(
        check(&manifest, &limits()),
        Err(Refusal::Guard(Guard::XmlDeclaration))
    );
}
