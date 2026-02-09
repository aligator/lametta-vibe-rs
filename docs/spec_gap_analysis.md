# Lametta Syntax Gap Analysis

Spec reference: https://github.com/LamettaLang/poc/blob/main/docs/syntax.md
Analyzed against local copy at `syntax.md` and implementation in `src/lib.rs`, `src/parser.rs`, and `src/transpiler.rs`.

## Declared in syntax surface but not implemented or only partial
- Namespaced imports are implemented via `include "module";` for stdlib modules (`fmt`, `os`, `bufio`, `strconv`, `strings`) and function calls like `fmt.println(...)`.
- General `include "path";` file-loading behavior is partial: includes are expanded by a lightweight preprocessor in `src/lib.rs`, but this is not yet a full module/import system with symbol scoping.
- Ownership ergonomics are partially improved in compiler lowering: string copy-parameters now adapt call arguments with `.to_string()` to avoid accidental move/use-after-move pain, but this is not yet a full borrow-checking or ownership-diagnostics model at Lametta level.
- Function attributes (`@name(...)`) parsing on declarations.
- Anonymous function declarations.
- `cast<T>(expr)` expression semantics are not end-to-end (currently degrades to Rust compile errors in tests).
- Several typed/advanced constructs present in AST/token enums but not end-to-end in parser/transpiler (stream ops, modifiers combinations, enum-focused workflows).
