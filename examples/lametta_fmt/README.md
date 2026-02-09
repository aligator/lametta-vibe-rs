# lametta_fmt (written in Lametta)

A Lametta CLI formatter implemented in Lametta.

## What it does
- Reads a `.lmt` file
- Normalizes newlines and tabs
- Places `{`, `}`, and `;` on dedicated lines
- Re-indents block structure with 4-space indentation
- Collapses long blank-line runs
- Writes formatted output to a target file (or overwrites input)

## Run
```bash
cargo run --bin lametta-rs -- examples/lametta_fmt/main.lmt out/src/generated.rs
rustc out/src/generated.rs -o out/generated_bin
./out/generated_bin
```

## Quick demo
```bash
printf 'test.lmt\nout/test_formatted.lmt\n' | ./out/generated_bin
```
