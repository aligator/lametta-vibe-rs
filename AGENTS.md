# AGENTS.md

## Project Summary
- `lametta-rs` is a Rust-based Lametta transpiler prototype.
- The main compiler pipeline lives in `src/lib.rs` (`transpile_source`) and performs:
  1. tokenization,
  2. parsing into an AST,
  3. transpilation to Rust source.
- `src/main.rs` is the CLI wrapper around the library pipeline.
- A helper runner in `src/bin/lmt_test.rs` transpiles `test.lmt`, compiles the generated Rust, and executes it.

## Lametta Language Spec
- Syntax reference: syntax.md

## Key Files
- `src/lib.rs`: library entrypoint and `transpile_source`.
- `src/main.rs`: CLI entrypoint (file/stdin input -> transpiled Rust output).
- `src/token.rs`: shared token/keyword/symbol definitions used by tokenizer and parser.
- `src/tokenizer.rs`: lexer implementation.
- `src/parser.rs`: parser implementation.
- `src/transpiler.rs`: AST-to-Rust transpilation.
- `src/ast.rs`: AST model.
- `src/bin/lmt_test.rs`: end-to-end local smoke runner.
- `test.lmt`: sample Lametta input.
- `out/src/generated.rs`: generated Rust output artifact.

## Common Commands
- Transpile Lametta source to Rust:
  - `cargo run --bin lametta-rs -- test.lmt out/src/generated.rs`
- Run the local end-to-end smoke flow:
  - `cargo run --bin lmt_test`
- Run tests:
  - `cargo test -q`

## Current State Notes
- Core tests are currently passing (`cargo test -q`).
- `cargo clippy -q` is currently clean for project source files.
- Parser token expectation now checks exact token equality, and numeric literal parsing reports errors instead of panicking.
- Compiler call lowering now adapts `str` copy-parameters with `.to_string()` at call sites, reducing generated-Rust move errors for repeated string argument usage.
- Generated artifacts in `out/` may still emit Rust compiler warnings depending on the input Lametta program.

## Rust Best Practices
- Keep module boundaries clean:
  - `tokenizer` and `parser` should share token types via `src/token.rs`, not by importing from each other.
  - Keep CLI logic in `src/main.rs`; compiler logic belongs in `src/lib.rs` and submodules.
- Prefer typed, recoverable errors over panics:
  - Avoid `unwrap`/`expect` in compiler paths for user input.
  - Return informative parser/transpiler errors that help locate invalid source constructs.
- Keep parser correctness strict:
  - Token expectations should validate exact tokens, not token categories.
  - Add regression tests for every parser bug fix.
- Favor AST-based transformations over string rewriting:
  - Extend parser/AST/transpiler behavior directly when possible.
  - Treat raw source-body normalization as a compatibility path, not a long-term default.
- Reduce duplication in transpiler lowering:
  - Prefer helper functions/table-driven dispatch for builtin/intrinsic mappings.
  - Reuse shared formatting/lowering utilities instead of duplicating logic across branches.
- Maintain code hygiene:
  - Run `cargo fmt`, `cargo clippy -q`, and `cargo test -q` before finalizing non-trivial changes.
  - Keep functions focused and side effects localized (especially stateful transpiler fields).

## Agent Guidance
- Treat the syntax spec above as the external source of truth for Lametta grammar/constructs.
- When changing parser/transpiler behavior, validate with both:
  - `cargo run --bin lmt_test`
  - `cargo test -q`
- Prefer running `cargo clippy -q` for compiler code quality checks after non-trivial Rust changes.
- Always update `docs/spec_gap_analysis.md` when implementing, changing, or fixing syntax/parsing/transpilation behavior so the documented gaps stay accurate.
- Keep generated artifacts in `out/` as build outputs; avoid editing them by hand unless debugging.
