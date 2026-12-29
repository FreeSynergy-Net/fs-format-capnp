# fs-format-capnp

The Cap'n Proto schema language read into a syntax tree (lexer, parser, tree, errors), in pure Rust, with no dependency. It is the reading side of the format `capnp`; the next step maps the tree onto schema objects (struct, field, enum, interface as object kinds). The Rust code is written by the upstream `capnpc` (unchanged); our generators are operators of their own.

Moved unchanged from the crate `capnp-compiler` of the repository `fs-tool-capnpc`; see `NOTICE`.

Written with AI assistance (Claude), reviewed by the maintainers.
