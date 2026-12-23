# fs-format-docx

The format package for Word documents (DOCX, Office Open XML) of FreeSynergy. It READS a DOCX into the document model (Markdown text) with a loss report; it does not write one.

**State: first slice (local).** DOCX is untrusted input (a zip of XML). The container is checked by the shared guard `fs-lib-archive-guard` before the converter sees a byte (entry count, names, nested archives, sizes counted while inflating, no zip64, no encryption, no document type or entity in XML parts). On top of that this package checks what only DOCX says: the content types name the main part `/word/document.xml` a Word document (a macro-enabled document has another type and is refused), every part of the package is listed in the content types (an unlisted part is refused), and no macro project stands in the package. What the text model cannot hold (styles, fields and tracked changes, headers and footers, pictures, embedded objects) is named in the loss report, never dropped silently.

The converter is `ferrodoc` (foreign code, wrapped and never forked, the exact version pinned). The package runs unsealed in the process of whoever calls it; the host says where it runs.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
