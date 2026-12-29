//! `fs-format-capnp`: the Cap'n Proto schema language read into a syntax tree.
//!
//! Pattern: Pipeline (the lexer gives tokens, the parser gives the tree of one file; errors are collected with their place). The reading
//! side only: no name resolution, no layout, no code. The tree is the first input of the schema objects (struct, field, enum, interface).
//! Moved unchanged from the crate `capnp-compiler`; the code writer stays the upstream `capnpc`.
#![warn(clippy::pedantic)]
#![cfg_attr(
    test,
    allow(
        clippy::assert_is_empty,
        reason = "emptiness asserts read clearer than slice comparisons"
    )
)]
#![allow(
    clippy::redundant_closure,
    clippy::redundant_closure_for_method_calls,
    reason = "fn-item paths to elided-lifetime parser methods fail higher-ranked inference"
)]
#![allow(
    clippy::match_same_arms,
    clippy::match_wildcard_for_single_variants,
    clippy::unused_self,
    reason = "explicit arms and uniform receivers keep stage code parallel to the reference"
)]
#![allow(
    clippy::cast_precision_loss,
    reason = "numeric literal conversion mirrors the reference compiler"
)]
#![allow(
    clippy::module_name_repetitions,
    reason = "re-exported names read better with their concept prefix"
)]
#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "internal stages share one error type"
)]
#![allow(
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    reason = "builders and getters are used for effect"
)]
#![allow(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    reason = "ported compiler routines mirror the C++ reference"
)]
#![allow(
    clippy::many_single_char_names,
    clippy::unreadable_literal,
    clippy::similar_names,
    clippy::struct_excessive_bools,
    clippy::wildcard_imports,
    clippy::enum_glob_use,
    clippy::items_after_statements,
    clippy::doc_markdown,
    reason = "hash constants, grammar flags and glob-imported kinds follow the reference implementation"
)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    reason = "Cap'n Proto layout arithmetic uses fixed-width fields"
)]


pub mod ast;
pub mod error;
pub mod lexer;
pub mod parser;
