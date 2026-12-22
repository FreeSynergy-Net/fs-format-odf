# fs-format-odf

The format package for OpenDocument text (ODF 1.3, `.odt`) of FreeSynergy: it reads an ODF file into the document model and writes the model back as ODF. It implements the one `Format` trait of the object layer, so any export or import workflow can name it; it holds no program and no data of its own.

**State: read and write slice.** ODF is untrusted input (a zip of XML): the archive is checked before the converter sees a byte, and what the text model cannot hold is listed in a loss report. This package runs UNSEALED, in the process of whoever calls it (`SEALED = false`); the host that runs it says where.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
