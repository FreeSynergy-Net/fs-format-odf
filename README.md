# fs-format-odf

The format package for OpenDocument text (ODF 1.3, `.odt`) of FreeSynergy: it reads an ODF file into the document model and writes the model back as ODF. It implements the one `Format` trait of the object layer, so any export or import workflow can name it; it holds no program and no data of its own.

**State: just started, no code yet.** The plan is in the checklist. ODF is untrusted input (a zip of XML): the limits and the loss report come first.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
