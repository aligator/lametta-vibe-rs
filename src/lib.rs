pub mod ast;
pub mod parser;
mod stdlib;
pub mod token;
pub mod tokenizer;
pub mod transpiler;

use std::collections::HashSet;

pub use parser::Parser;
pub use token::{Keyword, Symbol, Token};
pub use tokenizer::Tokenizer;
pub use transpiler::Transpiler;

fn parse_include_path(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    if !trimmed.starts_with("include ") {
        return None;
    }
    let first_quote = trimmed.find('"')?;
    let rest = &trimmed[first_quote + 1..];
    let second_quote_rel = rest.find('"')?;
    let second_quote = first_quote + 1 + second_quote_rel;
    let suffix = trimmed[second_quote + 1..].trim();
    if suffix != ";" {
        return None;
    }
    Some(&trimmed[first_quote + 1..second_quote])
}

fn expand_includes_recursive(
    source: &str,
    seen: &mut HashSet<String>,
) -> Result<String, String> {
    let mut out = String::new();

    for line in source.lines() {
        if let Some(target) = parse_include_path(line) {
            if let Some(module_src) = stdlib::module_source(target) {
                let key = format!("stdlib:{target}");
                if seen.insert(key) {
                    let expanded = expand_includes_recursive(module_src, seen)?;
                    out.push_str(&expanded);
                    if !expanded.ends_with('\n') {
                        out.push('\n');
                    }
                }
            } else {
                let key = format!("file:{target}");
                if seen.insert(key) {
                    let file_src = std::fs::read_to_string(target)
                        .map_err(|e| format!("Failed to include '{}': {}", target, e))?;
                    let expanded = expand_includes_recursive(&file_src, seen)?;
                    out.push_str(&expanded);
                    if !expanded.ends_with('\n') {
                        out.push('\n');
                    }
                }
            }
            continue;
        }

        out.push_str(line);
        out.push('\n');
    }

    Ok(out)
}

pub fn transpile_source(input: &str) -> Result<String, String> {
    let mut seen = HashSet::new();
    let expanded_source = expand_includes_recursive(input, &mut seen)?;
    let mut tokenizer = Tokenizer::new(expanded_source);
    let tokens = tokenizer.tokenize()?;

    let mut parser = Parser::new(tokens);
    let (functions, type_defs) = parser.parse_program()?;

    let mut transpiler = Transpiler::new();
    Ok(transpiler.transpile_program(functions, type_defs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_transpilation() {
        let lametta_code = r#"
            fun add(i32 a, i32 b) -> (i32 sum) {
                let i32 sum = a + b;
                return sum;
            }

            fun main() -> (i32 result) {
                let i32 x = 5;
                let i32 y = 10;
                let i32 result = add(x, y);
                return result;
            }
        "#;

        let rust_code = transpile_source(lametta_code).unwrap();

        assert!(rust_code.contains("fn add"));
        assert!(rust_code.contains("fn main"));
    }

    #[test]
    fn test_stdlib_is_emitted() {
        let lametta_code = r#"
            include "fmt";
            include "os";
            include "bufio";

            fun main() {
                fmt.println("hello");
            }
        "#;

        let rust_code = transpile_source(lametta_code).unwrap();

        assert!(rust_code.contains("fn os_read_file(path: String) -> String"));
        assert!(rust_code.contains("fn os_write_file(path: String, content: String)"));
        assert!(rust_code.contains("fn bufio_read_all() -> String"));
        assert!(rust_code.contains("std::fs::read_to_string(&(path)).unwrap_or_default()"));
        assert!(rust_code.contains("println!(\"{}\", \"hello\")"));
    }

    #[test]
    fn test_mismatched_delimiter_is_rejected() {
        let lametta_code = r#"
            fun main(i32 a] {
                return;
            }
        "#;

        let err = transpile_source(lametta_code).unwrap_err();
        assert!(err.contains("Expected Symbol(RParen), got Symbol(RBracket)"));
    }

    #[test]
    fn test_integer_overflow_is_reported_not_panicked() {
        let lametta_code = r#"
            fun main() {
                let i32 x = 999999999999999999999999999999999999999999999999999999;
                return;
            }
        "#;

        let err = transpile_source(lametta_code).unwrap_err();
        assert!(err.contains("Invalid integer literal"));
    }

    #[test]
    fn test_string_copy_params_clone_call_arguments() {
        let lametta_code = r#"
            fun echo(str s) -> (str out) {
                out = s;
            }

            fun main() {
                path = "x";
                echo(path);
                echo(path);
            }
        "#;

        let rust_code = transpile_source(lametta_code).unwrap();
        assert!(rust_code.contains("echo((path).to_string())"));
    }
}
