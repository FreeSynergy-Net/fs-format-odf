# Checklist: fs-format-odf

What is left to complete THIS repo (English; public).

- [ ] 23.12. The idea: a `Format` package for ODF 1.3 text (`.odt`), read and write, wrapping the existing crate `ferrodoc` (pin the exact version, take only the ODT part `ferrodoc-odt`, never fork); it declares its `FormatSpec` as data
- [ ] 23.12. Read slice DONE locally (branch unreviewed/c12-read-slice), advisor musts M1-M3 folded in 23.12.: every entry is read once and must hold EXACTLY the bytes its header declares (a lying header is `odf-size-lies`), the running real total is bound, duplicate names and a local name that differs from the central one are refused, EVERY .xml/.rdf entry (also META-INF/manifest.xml) must be UTF-8 without NUL and hold no document type or entity; every refusal a word; the loss report; `run_format` kit green; 13 archive tests. Open: the limits as a settings profile (K3; today consts with floors); the declaration has no field for "runs unsealed" (`SEALED = false` is a const and in the README: ask the format cut for the field); a document title as `name`
- [ ] 23.12. Write slice: DONE for the text (a `document` with `text/markdown` content is written through ferrodoc as ODT; the kit round trip passes); DONE 23.12.: the written bytes are checked with an independent zip reader (`tests/odf_output.rs`: `mimetype` first and stored, manifest and content part name version 1.3); open: what ferrodoc does with unknown content, named styles later
- [ ] 23.12. Check the crate before use: DONE for licence (MIT OR Apache-2.0), maintenance (one maintainer, last push 2026-10-06), MSRV 1.85, open issues (none about zip or XML safety), ODT write support; open: its own zip and XML limits (we guard with ours first), deny.toml check
- [ ] 23.12. Entry in `.fs/preapproved.toml` of fs-tool-release (C7, needs both advisors' rows) and the allowed-sources line of the registry
- [ ] 23.12. The export workflow `document.export` over `records.exchange@1` names this package until the format directory resolver exists (fs-module-document, fs-writers); then one `fs-starter fs-writers` run shows list, editor and export together
- [ ] 23.12. Platforms (CLAUDE.md section 4): no OS call in the core crate; keep wasm32-unknown-unknown and wasm32-wasip2 in sight
- [ ] 23.12. Cargo.lock: the library `fs-lib-archive-guard` 0.0.1 is not in the registry index yet (the head was built with a local `--config patch.freesynergy...`); when it is indexed, refresh the lock and the pin (`pin-refs.sh`) and rerun the gates before any push.

## Cards from the old central list (audit 23.12.2026; triage by the owner)

### Capture program track (23.12.)
- [ ] WR-1: WR-1: Land the fs-format-odf read and write slice (ODT, Format package over ferrodoc) once its review passes.
