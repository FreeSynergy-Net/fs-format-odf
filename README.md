# fs-format-odf

The OpenDocument text file format: how an `.odt` file is recognised, and (later) how a document is read from it and written to it.

A sheet-only package for now: no code, no crate. The sheet `formats.toml` declares the format (media type, ending, magic, standard, openness) as a `[[formats]]` table, and `metainfo.xml` is the manifest. The reader and the writer (a document of the module `document` in, an `.odt` out, and back) come as the next slices behind the one `Format` trait; foreign ODF code is wrapped in an adapter, never forked.

An `.odt` is a zip archive. The magic is the media type string of the stored `mimetype` entry (from byte 38), because the zip header alone is the one of every zip file. The magic is a prefix: a text template (`.ott`) and a master document (`.odm`) start with a longer string of the same beginning, so the ending decides between them.

## Status

Draft, not released. The `[[formats]]` reader of the sheet is not built yet (card on the format-sheet owner); the table follows the fields of `FormatSpec` in `fs-core-format`.

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## License

MIT OR Apache-2.0.
