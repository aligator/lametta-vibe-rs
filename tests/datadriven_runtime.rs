use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ASSETS_DIR: &str = "tests/assets/runtime";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CaseMode {
    Run,
    TranspileError,
    CompileError,
}

impl CaseMode {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "run" => Ok(Self::Run),
            "transpile_error" => Ok(Self::TranspileError),
            "compile_error" => Ok(Self::CompileError),
            other => Err(format!("unsupported case mode: {other}")),
        }
    }
}

#[derive(Debug)]
struct Case {
    name: String,
    mode: CaseMode,
    lametta_code: String,
    expected_stdout: String,
}

fn load_case(lmt_path: &Path) -> Result<Case, String> {
    if lmt_path.extension() != Some(OsStr::new("lmt")) {
        return Err(format!("not a .lmt file: {}", lmt_path.display()));
    }

    let stem = lmt_path
        .file_stem()
        .and_then(OsStr::to_str)
        .ok_or_else(|| format!("invalid case filename: {}", lmt_path.display()))?
        .to_string();

    let expect_path = lmt_path.with_extension("expect");
    let stdout_path = lmt_path.with_extension("stdout");

    let lametta_code = fs::read_to_string(lmt_path)
        .map_err(|e| format!("failed to read {}: {e}", lmt_path.display()))?;

    let mode = if expect_path.exists() {
        let raw = fs::read_to_string(&expect_path)
            .map_err(|e| format!("failed to read {}: {e}", expect_path.display()))?;
        CaseMode::parse(&raw)?
    } else {
        CaseMode::Run
    };

    let expected_stdout = if stdout_path.exists() {
        fs::read_to_string(&stdout_path)
            .map_err(|e| format!("failed to read {}: {e}", stdout_path.display()))?
    } else {
        String::new()
    };

    Ok(Case {
        name: stem,
        mode,
        lametta_code,
        expected_stdout,
    })
}

fn temp_case_dir(case_name: &str) -> Result<PathBuf, String> {
    let mut dir = std::env::temp_dir();
    dir.push(format!(
        "lametta-rs-tests-{}-{}-{}",
        std::process::id(),
        case_name,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| format!("clock error: {e}"))?
            .as_nanos()
    ));
    fs::create_dir_all(&dir).map_err(|e| format!("failed creating {}: {e}", dir.display()))?;
    Ok(dir)
}

fn normalize(s: &str) -> String {
    s.replace("\r\n", "\n")
}

fn run_case(case: &Case) -> Result<(), String> {
    let dir = temp_case_dir(&case.name)?;
    let input_path = dir.join(format!("{}.lmt", case.name));
    let rust_path = dir.join(format!("{}.rs", case.name));
    let bin_path = dir.join(format!("{}-bin", case.name));

    fs::write(&input_path, &case.lametta_code)
        .map_err(|e| format!("failed writing {}: {e}", input_path.display()))?;

    let transpile = Command::new(env!("CARGO_BIN_EXE_lametta-rs"))
        .arg(&input_path)
        .arg(&rust_path)
        .output()
        .map_err(|e| format!("failed to run transpiler for {}: {e}", case.name))?;

    match case.mode {
        CaseMode::TranspileError => {
            if transpile.status.success() {
                return Err(format!(
                    "case {} expected transpile_error, but transpile succeeded",
                    case.name
                ));
            }
            return Ok(());
        }
        CaseMode::Run | CaseMode::CompileError => {
            if !transpile.status.success() {
                return Err(format!(
                    "case {} transpile failed:\nstdout:\n{}\nstderr:\n{}",
                    case.name,
                    String::from_utf8_lossy(&transpile.stdout),
                    String::from_utf8_lossy(&transpile.stderr)
                ));
            }
        }
    }

    let compile = Command::new("rustc")
        .arg(&rust_path)
        .arg("-o")
        .arg(&bin_path)
        .output()
        .map_err(|e| format!("failed to run rustc for {}: {e}", case.name))?;

    match case.mode {
        CaseMode::CompileError => {
            if compile.status.success() {
                return Err(format!(
                    "case {} expected compile_error, but compile succeeded",
                    case.name
                ));
            }
            Ok(())
        }
        CaseMode::Run => {
            if !compile.status.success() {
                return Err(format!(
                    "case {} compile failed:\nstdout:\n{}\nstderr:\n{}",
                    case.name,
                    String::from_utf8_lossy(&compile.stdout),
                    String::from_utf8_lossy(&compile.stderr)
                ));
            }

            let run = Command::new(&bin_path)
                .output()
                .map_err(|e| format!("failed to run binary for {}: {e}", case.name))?;

            if !run.status.success() {
                return Err(format!(
                    "case {} runtime failed:\nstdout:\n{}\nstderr:\n{}",
                    case.name,
                    String::from_utf8_lossy(&run.stdout),
                    String::from_utf8_lossy(&run.stderr)
                ));
            }

            let actual = normalize(&String::from_utf8_lossy(&run.stdout));
            let expected = normalize(&case.expected_stdout);

            if actual != expected {
                return Err(format!(
                    "case {} stdout mismatch\nexpected:\n{:?}\nactual:\n{:?}",
                    case.name, expected, actual
                ));
            }

            Ok(())
        }
        CaseMode::TranspileError => unreachable!(),
    }
}

fn run_case_by_stem(dir: &str, stem: &str) {
    let lmt_path = Path::new(dir).join(format!("{stem}.lmt"));
    assert!(
        lmt_path.exists(),
        "missing case file: {}",
        lmt_path.display()
    );

    let case = load_case(&lmt_path).unwrap_or_else(|err| panic!("{err}"));
    run_case(&case).unwrap_or_else(|err| panic!("{err}"));
}

macro_rules! runtime_case {
    ($fn_name:ident, $stem:literal) => {
        #[test]
        fn $fn_name() {
            run_case_by_stem(ASSETS_DIR, $stem);
        }
    };
}

// Source of truth for syntax coverage:
// https://github.com/LamettaLang/poc/blob/main/docs/syntax.md
runtime_case!(runtime_01_basic_print, "01_basic_print");
runtime_case!(runtime_02_function_return, "02_function_return");
runtime_case!(runtime_03_if_else, "03_if_else");
runtime_case!(runtime_04_arithmetic_precedence, "04_arithmetic_precedence");
runtime_case!(runtime_05_methodmap_bind, "05_methodmap_bind");
runtime_case!(runtime_06_comments_whitespace, "06_comments_whitespace");
runtime_case!(
    runtime_07_named_params_colon_should_work,
    "07_named_params_colon_should_work"
);
runtime_case!(runtime_08_f128_compile_error, "08_f128_compile_error");
runtime_case!(
    runtime_09_for_loop_transpile_error,
    "09_for_loop_transpile_error"
);
runtime_case!(runtime_10_while_loop_should_work, "10_while_loop_should_work");
runtime_case!(runtime_11_match_transpile_error, "11_match_transpile_error");
runtime_case!(
    runtime_12_char_literal_should_work,
    "12_char_literal_should_work"
);
runtime_case!(runtime_13_pipe_operator_should_work, "13_pipe_operator_should_work");
runtime_case!(runtime_14_include_should_work, "14_include_should_work");
runtime_case!(runtime_15_until_should_work, "15_until_should_work");
runtime_case!(runtime_16_do_while_should_work, "16_do_while_should_work");
runtime_case!(
    runtime_17_stream_op_transpile_error,
    "17_stream_op_transpile_error"
);
runtime_case!(
    runtime_18_enum_definition_transpile_error,
    "18_enum_definition_transpile_error"
);
runtime_case!(
    runtime_19_anonymous_function_transpile_error,
    "19_anonymous_function_transpile_error"
);
runtime_case!(
    runtime_20_varargs_transpile_error,
    "20_varargs_transpile_error"
);
runtime_case!(
    runtime_21_attribute_transpile_error,
    "21_attribute_transpile_error"
);
runtime_case!(
    runtime_22_cast_expr_compile_error,
    "22_cast_expr_compile_error"
);
runtime_case!(
    runtime_23_named_params_should_work,
    "23_named_params_should_work"
);
runtime_case!(runtime_24_for_loop_should_work, "24_for_loop_should_work");
runtime_case!(runtime_25_match_should_work, "25_match_should_work");
runtime_case!(runtime_26_varargs_should_work, "26_varargs_should_work");
