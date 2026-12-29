# Open work – fs-format-capnp

- [ ] 29.12. Map the syntax tree onto schema object kinds (struct, field, enum, interface, annotation) and implement the `Format` trait of `fs-core-format`; the directory entry (`.capnp`).
- [ ] 29.12. Round-trip row against the official compiler's node set for the schemas of the one live user (`fs-connection-local`).
- [ ] 29.12. After `fs-tool-capnpc` depends on this crate: delete its copy of the four modules in the SAME wave (no second copy, no re-export).
- [ ] 29.12. Generator operator over the schema objects feeding upstream `capnpc` (foreign, unchanged); `cligen` and `mcpgen` as their own operators.
- [ ] 29.12. Open check: repos with an empty default branch and repos naming `capnp` only in a Cargo.toml are re-read when they get a main, before the old tool is deleted.
- [ ] First release 0.1.0 after the rows; the release caller stays pinned to the accepted signer `d31aa75d`.
- [ ] 29.12. The `Format` implementation refuses a file over a set byte size BEFORE the lexer reads it (the size is data in the limits, not a constant in code).
