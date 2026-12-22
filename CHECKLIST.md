# Checklist: fs-format-odf

What is left to complete THIS repo (English; public).

- [ ] 23.12. The idea: a `Format` package for ODF 1.3 text (`.odt`), read and write, wrapping the existing crate `ferrodoc` (pin the exact version, take only the ODT part `ferrodoc-odt`, never fork); it declares its `FormatSpec` as data
- [ ] 23.12. Read slice (ODF is untrusted input): zip limits as data with floors (entry count, total unpacked size, ratio, no nested archives, no paths outside the archive); XML without DTD or entities; reading through `ReadLimits` / `CheckedReading`; what the block model cannot hold is reported as `LeftOut` (the loss report), never dropped silently; every refusal is a word; an honest sealed/unsealed statement; the `object_format` kit run in the tests, one row per limit
- [ ] 23.12. Write slice: blocks to ODF 1.3 (named styles later); verify that the crate really writes ODF 1.3 and what it does with unknown content; write only what the model holds
- [ ] 23.12. Check the crate before use: licence against deny.toml, zip and XML behaviour, MSRV (1.85 against our 1.95), open issues; if it cannot do the above, an own adapter over `zip` and `quick-xml` written from the specification (never from GPL code)
- [ ] 23.12. Entry in `.fs/preapproved.toml` of fs-tool-release (C7, needs both advisors' rows) and the allowed-sources line of the registry
- [ ] 23.12. The export workflow `document.export` over `records.exchange@1` names this package until the format directory resolver exists (fs-module-document, fs-writers); then one `fs-starter fs-writers` run shows list, editor and export together
- [ ] 23.12. Platforms (CLAUDE.md section 4): no OS call in the core crate; keep wasm32-unknown-unknown and wasm32-wasip2 in sight
