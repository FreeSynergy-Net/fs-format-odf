# Changelog

Version = tag.

## 0.0.1
- Working version, only lightly tested, may change. Written with AI help (Claude Sonnet 5.5).
- Added: the read and write slice of the ODF format package behind the one `Format` trait (text documents, `.odt`, ODF 1.3). Reading turns an ODT into a `document` (Markdown text, media type `text/markdown`) with a loss report of what was left out. Writing takes a `document` whose media type is `text/markdown`, parses the Markdown and renders it as an ODT through `ferrodoc`; any other kind or media type is refused as not offered, and the write reports nothing left out.
- Added (safety of reading): the archive is checked before any byte reaches the converter. Every entry is read once and its size proven (a lying size is refused), duplicate and mismatching names are refused, every XML part must be UTF-8 and free of DOCTYPE and ENTITY. The sealed state is stated as a fact, not assumed. Every refusal is a word.
- Not yet: the shared archive guard as its own library, signatures. Only text documents are offered (no spreadsheets, no presentations).
