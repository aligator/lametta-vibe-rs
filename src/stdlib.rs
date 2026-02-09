pub fn module_source(name: &str) -> Option<&'static str> {
    match name {
        "fmt" | "print" => Some(include_str!("../stdlib/print.lmt")),
        "os" | "file_io" => Some(include_str!("../stdlib/file_io.lmt")),
        "bufio" | "stdin" => Some(include_str!("../stdlib/stdin.lmt")),
        "strconv" => Some(include_str!("../stdlib/strconv.lmt")),
        "strings" => Some(include_str!("../stdlib/strings.lmt")),
        _ => None,
    }
}
