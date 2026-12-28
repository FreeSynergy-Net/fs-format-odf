# Checklist of fs-format-odf

- [ ] The reader of the `[[formats]]` table (format sheet role) exists in `fs-format-fsp`; this sheet then reads without a change, or the field names are corrected here first.
- [ ] The header lines of the sheet (`format = "fsp/1"` and the role word of a format sheet) are decided with the owner of `fs-format-fsp` and added.
- [ ] Read slice: ODF text to the block model of `fs-lib-document` (headings, paragraphs, lists, links, tables; what the model cannot hold is named in `loses`, never dropped silently), behind the one `Format` trait. Choose the ODF crate by facts first (licence, maintenance, size, the pinned version of upstream: foreign code is wrapped in an adapter and never forked, `[patch]` only); the candidate named in the first cut is `ferrodoc`, to be verified on crates.io.
- [ ] Write slice: blocks to ODF 1.3, byte-stable (fixed order, the `mimetype` entry first and stored), read back and compared like the AppStream writer.
- [ ] Limits of the reader for foreign files (zip bomb: entry count, unpacked size, nesting; no external entity, no link to a file or a URL followed); a security-class row.
- [ ] Sheets of the other ODF types (spreadsheet `ods`, presentation `odp`, drawing `odg`) when a module needs them: one `[[formats]]` table each, the media types are `application/vnd.oasis.opendocument.spreadsheet`, `.presentation`, `.graphics`.
- [ ] The Windows caller workflow is added when the tool's Windows check has a docs-only mode for sheet-only repos.
- [ ] The `<release>` entry is added to `metainfo.xml` when the package is tagged.
