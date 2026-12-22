//! The format `application/vnd.oasis.opendocument.text`: reads an ODT into the things to make for a `document`, writes a document
//! as an ODT.
//!
//! Pattern: Adapter (the foreign converter `ferrodoc`, wrapped and never forked) behind the one `Format` trait, with a Guard in
//! front of it ([`check`](crate::archive::check)): the converter only sees bytes that kept every bound. The text of the document
//! is Markdown (`mediaType` = `text/markdown`), the way the module `document` stores it; what the text model cannot hold is
//! reported as `LeftOut`, never dropped silently. This package runs in the process of whoever calls it; it does NOT claim to be
//! sealed (the host decides where it runs and says so).

use std::io::{Read, Write};

use fs_kernel_formats::{FormatSpec, KindKey};
use fs_kernel_interfaces::object::{
    Format, FormatProblem, Keyed, LeftOut, Made, Node, ReadLimits, Reading, Written,
};

use crate::archive::{Inventory, check};
use crate::limits::ArchiveLimits;
use crate::refusal::Refusal;
use crate::spec::{LOSES, SHAPE, spec};

/// The media type of the text the reading makes and the writing takes.
pub const TEXT_MEDIA_TYPE: &str = "text/markdown";

/// The ODT format package.
#[derive(Clone, Debug)]
pub struct OdfText {
    spec: FormatSpec,
}

impl Default for OdfText {
    fn default() -> Self {
        Self { spec: spec() }
    }
}

impl Keyed for OdfText {
    fn key(&self) -> &str {
        self.spec.media_type.as_str()
    }
}

/// What the text model could not carry, from the declaration and from what the archive holds.
fn left_out(found: Inventory) -> Vec<LeftOut> {
    let mut out: Vec<LeftOut> = LOSES
        .iter()
        .map(|what| LeftOut::new(what, "the text model does not hold it"))
        .collect();
    if found.pictures {
        out.push(LeftOut::new(
            "pictures",
            "this file has pictures; none is carried",
        ));
    }
    if found.objects {
        out.push(LeftOut::new(
            "embedded objects",
            "this file has embedded objects; none is carried",
        ));
    }
    out
}

fn value_of<'a>(node: &'a Node, path: &str) -> Option<&'a str> {
    node.values
        .iter()
        .find(|v| v.path == path)
        .map(|v| v.text.as_str())
}

impl Format for OdfText {
    fn spec(&self) -> &FormatSpec {
        &self.spec
    }

    fn read(
        &self,
        bytes: &mut dyn Read,
        into: &KindKey,
        limits: ReadLimits,
    ) -> Result<Reading, FormatProblem> {
        if !self.spec.shapes.contains(into) {
            return Err(FormatProblem::NotOffered);
        }
        if limits.made == 0 {
            return Err(FormatProblem::TooLarge);
        }
        let mut data = Vec::new();
        bytes
            .take(limits.bytes.saturating_add(1))
            .read_to_end(&mut data)
            .map_err(|e| FormatProblem::Io(e.to_string()))?;
        if u64::try_from(data.len()).unwrap_or(u64::MAX) > limits.bytes {
            return Err(FormatProblem::TooLarge);
        }
        let found = check(&data, &ArchiveLimits::for_reading(limits)).map_err(Refusal::problem)?;
        let doc = ferrodoc::parse(&data, ferrodoc::Format::Odt)
            .map_err(|_| Refusal::Unreadable.problem())?;
        let text = ferrodoc::render(&doc, ferrodoc::Format::Markdown)
            .map_err(|_| Refusal::Unreadable.problem())?;
        let text = String::from_utf8(text).map_err(|_| Refusal::Unreadable.problem())?;
        let mut reading = Reading::default();
        reading.made.push(
            Made::record(0)
                .with("mediaType", TEXT_MEDIA_TYPE)
                .with("content", &text),
        );
        reading.left_out = left_out(found);
        Ok(reading)
    }

    fn write(&self, tree: &Node, out: &mut dyn Write) -> Result<Written, FormatProblem> {
        if tree.kind != SHAPE {
            return Err(FormatProblem::NotOffered);
        }
        let media = value_of(tree, "mediaType").unwrap_or(TEXT_MEDIA_TYPE);
        if media != TEXT_MEDIA_TYPE {
            return Err(FormatProblem::NotOffered);
        }
        let text = value_of(tree, "content").unwrap_or_default();
        let doc = ferrodoc::parse(text.as_bytes(), ferrodoc::Format::Markdown)
            .map_err(|_| Refusal::Unreadable.problem())?;
        let bytes = ferrodoc::render(&doc, ferrodoc::Format::Odt)
            .map_err(|e| FormatProblem::Io(e.to_string()))?;
        out.write_all(&bytes)
            .map_err(|e| FormatProblem::Io(e.to_string()))?;
        Ok(Written::default())
    }
}
