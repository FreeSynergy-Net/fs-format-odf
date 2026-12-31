# Changelog

Version = tag.

## Unreleased

- (AI help, Claude Sonnet 5.5) The registry index is the sparse index of the Repository (R5): config, lock and CI patch name it; no code change.

## 0.0.1
- Working version, only lightly tested, may change. Written with AI help (Claude Sonnet 5.5).
- Changed (AI-written, Claude Sonnet 5.5, C15; WR-9; breaking in a not yet released package): the archive checks are the shared guard `fs-lib-archive-guard` (zip containers; one source for ODF and DOCX). `archive.rs` keeps the ODF facts as data (`POLICY`) and the type rule (the part `mimetype`); `limits.rs`, `header.rs` and the generic refusal words are gone (`Refusal::Guard(..)` carries them, codes stay `odf-<word>`). New refusals from the guard: zip64, encrypted entries, methods other than stored/deflate, an ambiguous end record, a `:` in a name, a nested archive by its magic bytes.
- Added: the read and write slice of the ODF format package behind the one `Format` trait (text documents, `.odt`, ODF 1.3). Reading turns an ODT into a `document` (Markdown text, media type `text/markdown`) with a loss report of what was left out. Writing takes a `document` whose media type is `text/markdown`, parses the Markdown and renders it as an ODT through `ferrodoc`; any other kind or media type is refused as not offered, and the write reports nothing left out.
- Added (safety of reading): the archive is checked before any byte reaches the converter. Every entry is read once and its size proven (a lying size is refused), duplicate and mismatching names are refused, every XML part must be UTF-8 and free of DOCTYPE and ENTITY. The sealed state is stated as a fact, not assumed. Every refusal is a word.
- Not yet: the shared archive guard as its own library, signatures. Only text documents are offered (no spreadsheets, no presentations).
