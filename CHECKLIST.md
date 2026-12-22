# Checklist: fs-format-odf

What is left to complete THIS repo (English; public).

- [ ] 23.12. The idea: a `Format` package for ODF 1.3 text (`.odt`), read and write, wrapping the existing crate `ferrodoc` (pin the exact version, take only the ODT part `ferrodoc-odt`, never fork); it declares its `FormatSpec` as data
- [ ] 23.12. Read slice DONE locally (branch unreviewed/c12-read-slice): zip limits with floors (`ArchiveLimits`, entries, ratio, total unpacked, no nested archives, no outside paths), no document type or entity in the four XML parts, every refusal a word (`Refusal`), the loss report (`LeftOut`, from the declaration plus pictures and objects found), `run_format` kit green, 9 archive tests. Open: the limits as a settings profile (today the defaults are consts with floors); ODF XML parts other than the four are not scanned; a document title as `name`; the sealed statement is the host's (this package runs in the caller's process and says nothing of sealing)
- [ ] 23.12. Write slice: DONE for the text (a `document` with `text/markdown` content is written through ferrodoc as ODT; the kit round trip passes); open: verify the output is ODF 1.3 exactly and what ferrodoc does with unknown content, named styles later
- [ ] 23.12. Check the crate before use: DONE for licence (MIT OR Apache-2.0), maintenance (one maintainer, last push 2026-10-06), MSRV 1.85, open issues (none about zip or XML safety), ODT write support; open: its own zip and XML limits (we guard with ours first), deny.toml check
- [ ] 23.12. Entry in `.fs/preapproved.toml` of fs-tool-release (C7, needs both advisors' rows) and the allowed-sources line of the registry
- [ ] 23.12. The export workflow `document.export` over `records.exchange@1` names this package until the format directory resolver exists (fs-module-document, fs-writers); then one `fs-starter fs-writers` run shows list, editor and export together
- [ ] 23.12. Platforms (CLAUDE.md section 4): no OS call in the core crate; keep wasm32-unknown-unknown and wasm32-wasip2 in sight
