use std::collections::{HashMap, HashSet};

use crate::ast::*;

pub struct Transpiler {
    indent_level: usize,
    type_aliases: HashMap<String, Type>,
    function_varargs: HashMap<String, usize>,
    function_signatures: HashMap<String, Vec<Parameter>>,
    current_function: Option<String>,
    scopes: Vec<HashSet<String>>,
    allowed_member_calls: HashSet<String>,
}

impl Default for Transpiler {
    fn default() -> Self {
        Self::new()
    }
}

impl Transpiler {
    pub fn new() -> Self {
        Self {
            indent_level: 0,
            type_aliases: HashMap::new(),
            function_varargs: HashMap::new(),
            function_signatures: HashMap::new(),
            current_function: None,
            scopes: Vec::new(),
            allowed_member_calls: HashSet::new(),
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashSet::new());
    }

    fn pop_scope(&mut self) {
        let _ = self.scopes.pop();
    }

    fn declare_var(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string());
        }
    }

    fn is_declared(&self, name: &str) -> bool {
        self.scopes.iter().rev().any(|scope| scope.contains(name))
    }

    fn indent(&mut self) {
        self.indent_level += 1;
    }

    fn dedent(&mut self) {
        if self.indent_level > 0 {
            self.indent_level -= 1;
        }
    }

    fn transpile_type(&mut self, typ: &Type) -> String {
        match typ {
            Type::Primitive(p) => self.transpile_primitive_type(p),
            Type::Array(t, size) => format!("[{}; {}]", self.transpile_type(t), size),
            Type::Vector(t) => format!("Vec<{}>", self.transpile_type(t)),
            Type::List(t) => format!("LinkedList<{}>", self.transpile_type(t)),
            Type::Set(t) => format!("HashSet<{}>", self.transpile_type(t)),
            Type::Dict(k, v) => format!(
                "HashMap<{}, {}>",
                self.transpile_type(k),
                self.transpile_type(v)
            ),
            Type::Tuple(types) => {
                let types_str: Vec<_> = types.iter().map(|t| self.transpile_type(t)).collect();
                format!("({})", types_str.join(", "))
            }
            Type::Struct(name) => name.clone(),
            Type::MethodMap(name) => name.clone(),
            Type::Optional(t) => format!("Option<{}>", self.transpile_type(t)),
            Type::Expect(t) => format!("Result<{}, Error>", self.transpile_type(t)),
            Type::Address => "usize".to_string(),
            Type::String => "String".to_string(),
            Type::Any => "Box<dyn Any>".to_string(),
            Type::Auto => "/* auto */".to_string(),
            Type::Enum(name) => name.clone(),
            Type::Variant(types) => {
                let types_str: Vec<_> = types.iter().map(|t| self.transpile_type(t)).collect();
                format!("enum Variant {{ {}}}", types_str.join(", "))
            }
            Type::Handle => "Rc<RefCell<dyn Resource>>".to_string(),
            Type::Function(params, rets) => {
                let params_str: Vec<_> = params.iter().map(|t| self.transpile_type(t)).collect();
                let rets_str: Vec<_> = rets.iter().map(|t| self.transpile_type(t)).collect();
                if rets.len() == 1 {
                    format!(
                        "fn({}) -> {}",
                        params_str.join(", "),
                        self.transpile_type(&rets[0])
                    )
                } else {
                    format!("fn({}) -> ({})", params_str.join(", "), rets_str.join(", "))
                }
            }
            Type::Named(name) => {
                if let Some(alias) = self.type_aliases.get(name).cloned() {
                    self.transpile_type(&alias)
                } else {
                    name.clone()
                }
            }
        }
    }

    fn transpile_primitive_type(&mut self, p: &PrimitiveType) -> String {
        match p {
            PrimitiveType::U8 => "u8".to_string(),
            PrimitiveType::I8 => "i8".to_string(),
            PrimitiveType::U16 => "u16".to_string(),
            PrimitiveType::I16 => "i16".to_string(),
            PrimitiveType::U32 => "u32".to_string(),
            PrimitiveType::I32 => "i32".to_string(),
            PrimitiveType::U64 => "u64".to_string(),
            PrimitiveType::I64 => "i64".to_string(),
            PrimitiveType::U128 => "u128".to_string(),
            PrimitiveType::I128 => "i128".to_string(),
            PrimitiveType::UInt => "usize".to_string(),
            PrimitiveType::Int => "isize".to_string(),
            PrimitiveType::F32 => "f32".to_string(),
            PrimitiveType::F64 => "f64".to_string(),
            PrimitiveType::F128 => "f128".to_string(),
            PrimitiveType::Float => "f64".to_string(),
            PrimitiveType::C32 => "(f32, f32)".to_string(),
            PrimitiveType::C64 => "(f64, f64)".to_string(),
            PrimitiveType::C128 => "(f64, f64)".to_string(),
            PrimitiveType::Complex => "(f64, f64)".to_string(),
            PrimitiveType::Bool => "bool".to_string(),
        }
    }

    fn default_value_for_type(&mut self, typ: &Type) -> String {
        match typ {
            Type::Primitive(p) => match p {
                PrimitiveType::Bool => "false".to_string(),
                _ => "0".to_string(),
            },
            Type::String => "String::new()".to_string(),
            Type::Vector(_) => "Vec::new()".to_string(),
            Type::List(_) => "LinkedList::new()".to_string(),
            Type::Set(_) => "HashSet::new()".to_string(),
            Type::Dict(_, _) => "HashMap::new()".to_string(),
            Type::Optional(_) => "None".to_string(),
            Type::Expect(inner) => format!("Ok({})", self.default_value_for_type(inner)),
            Type::MethodMap(name) => format!("{} {{ this: Box::new(()) }}", name),
            Type::Tuple(types) => {
                let vals: Vec<_> = types
                    .iter()
                    .map(|t| self.default_value_for_type(t))
                    .collect();
                format!("({})", vals.join(", "))
            }
            Type::Named(name) => {
                if let Some(alias) = self.type_aliases.get(name).cloned() {
                    self.default_value_for_type(&alias)
                } else {
                    "Default::default()".to_string()
                }
            }
            _ => "Default::default()".to_string(),
        }
    }

    fn normalize_raw_expr(&self, raw: &str) -> String {
        let mut s = raw.to_string();
        s = s.replace("this . ", "self.this.");
        s = s.replace(" . ", ".");
        s = s.replace(". add (", ".push(");
        s = s.replace(".add (", ".push(");
        s = s.replace(".push (", ".push(");
        s = s.replace("( ", "(").replace(" )", ")");
        s = s.replace(" , ", ", ");
        s = s.replace(".add(", ".push(");

        // Minimal cast<str>(x) -> (x).to_string()
        while let Some(start) = s.find("cast < str > (") {
            let after = &s[start + "cast < str > (".len()..];
            if let Some(end_rel) = after.find(')') {
                let inner = after[..end_rel].trim();
                let replacement = format!("&format!(\"{{}}\", {})", inner);
                let end = start + "cast < str > (".len() + end_rel + 1;
                s.replace_range(start..end, &replacement);
            } else {
                break;
            }
        }
        s.trim().to_string()
    }

    fn adjust_stringy_ops(
        &mut self,
        expr: &str,
        common_fields: &Option<Vec<StructField>>,
    ) -> String {
        let mut s = expr.to_string();

        if let Some(pos_plus) = s.find(" + ") {
            let lhs = s[..pos_plus].trim().to_string();
            if lhs.starts_with("self.this.") && !lhs.ends_with(".clone()") {
                s = format!("{}.clone(){}", lhs, &s[pos_plus..]);
            }
        }

        if let Some(fields) = common_fields {
            for f in fields {
                let field_ty = self.transpile_type(&f.typ);
                if field_ty == "Vec<String>" {
                    let pat = format!("self.this.{}.push(", f.name);
                    if let Some(start) = s.find(&pat) {
                        let arg_start = start + pat.len();
                        if let Some(end_rel) = s[arg_start..].find(')') {
                            let end = arg_start + end_rel;
                            let arg = s[arg_start..end].trim().to_string();
                            if !arg.ends_with(".to_string()") {
                                let repl = format!("{}.to_string()", arg);
                                s.replace_range(arg_start..end, &repl);
                            }
                        }
                    }
                }
            }
        }

        s
    }

    fn transpile_memory_modifier(&self, modifier: &MemoryModifier) -> &'static str {
        match modifier {
            MemoryModifier::Copy => "",
            MemoryModifier::Ref => "&",
            MemoryModifier::Const => "&",
            MemoryModifier::Move => "",
        }
    }

    fn resolves_to_string_type(&self, typ: &Type) -> bool {
        match typ {
            Type::String => true,
            Type::Named(name) => self
                .type_aliases
                .get(name)
                .map(|alias| self.resolves_to_string_type(alias))
                .unwrap_or(false),
            _ => false,
        }
    }

    fn adapt_arg_for_param(&self, arg: String, param: &Parameter) -> String {
        match param.modifier {
            MemoryModifier::Ref | MemoryModifier::Const => {
                if arg.trim_start().starts_with('&') {
                    arg
                } else {
                    format!("&({})", arg)
                }
            }
            MemoryModifier::Move => arg,
            MemoryModifier::Copy => {
                if self.resolves_to_string_type(&param.typ) {
                    format!("({}).to_string()", arg)
                } else {
                    arg
                }
            }
        }
    }

    fn adapt_call_args_for_function(&self, func_name: &str, args: Vec<String>) -> Vec<String> {
        if let Some(params) = self.function_signatures.get(func_name) {
            args.into_iter()
                .enumerate()
                .map(|(idx, arg)| {
                    if let Some(param) = params.get(idx) {
                        self.adapt_arg_for_param(arg, param)
                    } else {
                        arg
                    }
                })
                .collect()
        } else {
            args
        }
    }

    fn transpile_literal(&mut self, lit: &Literal) -> String {
        match lit {
            Literal::Int(_, s) => s.clone(),
            Literal::Float(_, s) => s.clone(),
            Literal::Bool(true) => "true".to_string(),
            Literal::Bool(false) => "false".to_string(),
            Literal::String(s) => format!("\"{}\"", s.escape_default()),
            Literal::Char(c) => format!("'{}'", c.escape_default()),
            Literal::None => "None".to_string(),
            Literal::Unit => "()".to_string(),
        }
    }

    fn transpile_expr(&mut self, expr: &Expr) -> String {
        match expr {
            Expr::Literal(lit) => self.transpile_literal(lit),
            Expr::Identifier(id) => id.clone(),
            Expr::BinaryOp(left, op, right) => {
                let left_str = self.transpile_expr(left);
                let right_str = self.transpile_expr(right);
                match op {
                    BinaryOp::Add => format!("({} + {})", left_str, right_str),
                    BinaryOp::Sub => format!("({} - {})", left_str, right_str),
                    BinaryOp::Mul => format!("({} * {})", left_str, right_str),
                    BinaryOp::Div => format!("({} / {})", left_str, right_str),
                    BinaryOp::Mod => format!("({} % {})", left_str, right_str),
                    BinaryOp::BitAnd => format!("({} & {})", left_str, right_str),
                    BinaryOp::BitOr => format!("({} | {})", left_str, right_str),
                    BinaryOp::BitXor => format!("({} ^ {})", left_str, right_str),
                    BinaryOp::Shl => format!("({} << {})", left_str, right_str),
                    BinaryOp::Shr => format!("({} >> {})", left_str, right_str),
                    BinaryOp::UShr => format!("({} >> {})", left_str, right_str), // Note: Rust doesn't have >>>, use >>
                    BinaryOp::And => format!("({} && {})", left_str, right_str),
                    BinaryOp::Or => format!("({} || {})", left_str, right_str),
                    BinaryOp::Eq => format!("({} == {})", left_str, right_str),
                    BinaryOp::Ne => format!("({} != {})", left_str, right_str),
                    BinaryOp::Lt => format!("({} < {})", left_str, right_str),
                    BinaryOp::Le => format!("({} <= {})", left_str, right_str),
                    BinaryOp::Gt => format!("({} > {})", left_str, right_str),
                    BinaryOp::Ge => format!("({} >= {})", left_str, right_str),
                    BinaryOp::Concat => format!("({} + {})", left_str, right_str),
                    BinaryOp::Repeat => format!("{}.repeat({})", left_str, right_str),
                    BinaryOp::Assign => format!("{} = {}", left_str, right_str),
                    BinaryOp::Member => format!("{}.{}", left_str, right_str),
                    BinaryOp::StreamForEach => {
                        format!("{}.iter().map(|x| {}).collect()", left_str, right_str)
                    }
                    BinaryOp::StreamFilter => {
                        format!("{}.iter().filter(|x| {}).collect()", left_str, right_str)
                    }
                    BinaryOp::StreamReduce => {
                        format!("{}.iter().fold(None, |acc, x| {})", left_str, right_str)
                    }
                    BinaryOp::StreamFlatten => format!("{}.iter().flatten().collect()", left_str),
                    BinaryOp::StreamGroup => {
                        format!("{}.chunks({}).collect()", left_str, right_str)
                    }
                }
            }
            Expr::UnaryOp(op, expr) => {
                let expr_str = self.transpile_expr(expr);
                match op {
                    UnaryOp::Not => format!("!{}", expr_str),
                    UnaryOp::Neg => format!("-{}", expr_str),
                    UnaryOp::BitNot => format!("!{}", expr_str),
                    UnaryOp::Length => format!("{}.len()", expr_str),
                    UnaryOp::Deref => format!("*{}", expr_str),
                }
            }
            Expr::Call(func, args) => {
                if let Expr::Member(obj, member) = &**func
                    && let Expr::Identifier(namespace) = &**obj
                {
                    let mapped_name = match (namespace.as_str(), member.as_str()) {
                        ("fmt", "println") => Some("print"),
                        ("os", "read_file") => Some("os_read_file"),
                        ("os", "write_file") => Some("os_write_file"),
                        ("os", "append_file") => Some("os_append_file"),
                        ("bufio", "read_all") => Some("bufio_read_all"),
                        ("bufio", "read_line") => Some("bufio_read_line"),
                        ("strconv", "atoi") => Some("strconv_atoi"),
                        ("strings", "has_prefix") => Some("strings_has_prefix"),
                        ("strings", "trim_prefix") => Some("strings_trim_prefix"),
                        ("strings", "replace_all") => Some("strings_replace_all"),
                        ("strings", "lines") => Some("strings_lines"),
                        _ => None,
                    };
                    if let Some(name) = mapped_name {
                        let bridged = Expr::Call(
                            Box::new(Expr::Identifier(name.to_string())),
                            args.clone(),
                        );
                        return self.transpile_expr(&bridged);
                    }
                }
                if let Expr::Identifier(func_name) = &**func {
                    if func_name == "fmt_println" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.is_empty() {
                            return "println!()".to_string();
                        }
                        if args_str.len() == 1 {
                            return format!("println!(\"{{}}\", {})", args_str[0]);
                        }
                        let fmt = std::iter::repeat_n("{}", args_str.len())
                            .collect::<Vec<_>>()
                            .join(" ");
                        return format!("println!(\"{}\", {})", fmt, args_str.join(", "));
                    }
                    if func_name == "print" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.is_empty() {
                            return "println!()".to_string();
                        }
                        if args_str.len() == 1 {
                            return format!("println!(\"{{}}\", {})", args_str[0]);
                        }
                        let fmt = std::iter::repeat_n("{}", args_str.len())
                            .collect::<Vec<_>>()
                            .join(" ");
                        return format!("println!(\"{}\", {})", fmt, args_str.join(", "));
                    }
                    if func_name == "__print" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.is_empty() {
                            return "println!()".to_string();
                        }
                        if args_str.len() == 1 {
                            return format!("println!(\"{{}}\", {})", args_str[0]);
                        }
                        let fmt = std::iter::repeat_n("{}", args_str.len())
                            .collect::<Vec<_>>()
                            .join(" ");
                        return format!("println!(\"{}\", {})", fmt, args_str.join(", "));
                    }
                    if func_name == "__read_file" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 1 {
                            return format!(
                                "std::fs::read_to_string(&({})).unwrap_or_default()",
                                args_str[0]
                            );
                        }
                    }
                    if func_name == "__write_file" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 2 {
                            return format!(
                                "{{ let _ = std::fs::write(&({}), &({})); }}",
                                args_str[0], args_str[1]
                            );
                        }
                    }
                    if func_name == "__append_file" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 2 {
                            return format!(
                                "{{ if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&({})) {{ let _ = std::io::Write::write_all(&mut file, ({}).as_bytes()); }} }}",
                                args_str[0], args_str[1]
                            );
                        }
                    }
                    if func_name == "__read_stdin" {
                        return "{ let mut input = String::new(); let mut stdin = std::io::stdin(); let _ = std::io::Read::read_to_string(&mut stdin, &mut input); input }".to_string();
                    }
                    if func_name == "__read_line" {
                        return "{ let mut input = String::new(); let _ = std::io::stdin().read_line(&mut input); if input.ends_with('\\n') { input.pop(); if input.ends_with('\\r') { input.pop(); } } input }".to_string();
                    }
                    if func_name == "__atoi" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 1 {
                            return format!("{}.trim().parse::<isize>().unwrap_or(0)", args_str[0]);
                        }
                    }
                    if func_name == "__has_prefix" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 2 {
                            return format!("{}.starts_with(&{})", args_str[0], args_str[1]);
                        }
                    }
                    if func_name == "__trim_prefix" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 2 {
                            return format!(
                                "{{ let s = {}; let p = {}; if let Some(rest) = s.strip_prefix(&p) {{ rest.to_string() }} else {{ s.to_string() }} }}",
                                args_str[0], args_str[1]
                            );
                        }
                    }
                    if func_name == "__replace_all" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 3 {
                            return format!(
                                "{}.replace(&{}, &{})",
                                args_str[0], args_str[1], args_str[2]
                            );
                        }
                    }
                    if func_name == "__lines" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 1 {
                            return format!(
                                "{}.lines().map(|s| s.to_string()).collect::<Vec<String>>()",
                                args_str[0]
                            );
                        }
                    }
                    if func_name == "os_read_file" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 1 {
                            return format!(
                                "std::fs::read_to_string(&({})).unwrap_or_default()",
                                args_str[0]
                            );
                        }
                    }
                    if func_name == "os_write_file" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 2 {
                            return format!(
                                "{{ let _ = std::fs::write(&({}), &({})); }}",
                                args_str[0], args_str[1]
                            );
                        }
                    }
                    if func_name == "os_append_file" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 2 {
                            return format!(
                                "{{ if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&({})) {{ let _ = std::io::Write::write_all(&mut file, ({}).as_bytes()); }} }}",
                                args_str[0], args_str[1]
                            );
                        }
                    }
                    if func_name == "bufio_read_all" {
                        return "{ let mut input = String::new(); let mut stdin = std::io::stdin(); let _ = std::io::Read::read_to_string(&mut stdin, &mut input); input }".to_string();
                    }
                    if func_name == "bufio_read_line" {
                        return "{ let mut input = String::new(); let _ = std::io::stdin().read_line(&mut input); if input.ends_with('\\n') { input.pop(); if input.ends_with('\\r') { input.pop(); } } input }".to_string();
                    }
                    if func_name == "strconv_atoi" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 1 {
                            return format!("{}.trim().parse::<isize>().unwrap_or(0)", args_str[0]);
                        }
                    }
                    if func_name == "strings_has_prefix" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 2 {
                            return format!("{}.starts_with(&{})", args_str[0], args_str[1]);
                        }
                    }
                    if func_name == "strings_trim_prefix" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 2 {
                            return format!(
                                "{{ let s = {}; let p = {}; if let Some(rest) = s.strip_prefix(&p) {{ rest.to_string() }} else {{ s.to_string() }} }}",
                                args_str[0], args_str[1]
                            );
                        }
                    }
                    if func_name == "strings_replace_all" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 3 {
                            return format!(
                                "{}.replace(&{}, &{})",
                                args_str[0], args_str[1], args_str[2]
                            );
                        }
                    }
                    if func_name == "strings_lines" {
                        let args_str: Vec<_> =
                            args.iter().map(|arg| self.transpile_expr(arg)).collect();
                        if args_str.len() == 1 {
                            return format!(
                                "{}.lines().map(|s| s.to_string()).collect::<Vec<String>>()",
                                args_str[0]
                            );
                        }
                    }
                }
                if let Expr::Member(_obj, member) = &**func
                    && member != "new"
                    && !self.allowed_member_calls.contains(member)
                {
                    return format!(
                        "compile_error!(\"Direct member call '.{}(...)' is not allowed. Use stdlib functions instead.\")",
                        member
                    );
                }
                let func_str = self.transpile_expr(func);
                let mut args_str: Vec<_> = args.iter().map(|arg| self.transpile_expr(arg)).collect();
                if let Expr::Identifier(func_name) = &**func {
                    args_str = self.adapt_call_args_for_function(func_name, args_str);
                }
                if let Expr::Identifier(func_name) = &**func
                    && let Some(&fixed_count) = self.function_varargs.get(func_name)
                    && args_str.len() >= fixed_count
                {
                    let mut call_args: Vec<String> = args_str[..fixed_count].to_vec();
                    let vararg_values = &args_str[fixed_count..];
                    call_args.push(format!("vec![{}]", vararg_values.join(", ")));
                    return format!("{}({})", func_str, call_args.join(", "));
                }
                format!("{}({})", func_str, args_str.join(", "))
            }
            Expr::Member(obj, member) => {
                let obj_str = self.transpile_expr(obj);
                if member == "new"
                    && obj_str
                        .chars()
                        .next()
                        .map(|c| c.is_ascii_uppercase())
                        .unwrap_or(false)
                {
                    format!("{}::{}", obj_str, member)
                } else {
                    format!("{}.{}", obj_str, member)
                }
            }
            Expr::Index(obj, idx) => {
                let obj_str = self.transpile_expr(obj);
                let idx_str = self.transpile_expr(idx);
                format!("{}[{}]", obj_str, idx_str)
            }
            Expr::Range(start, end, step) => {
                let start_str = self.transpile_expr(start);
                let end_str = self.transpile_expr(end);
                let step_str = self.transpile_expr(step);
                format!("({}..{}).step_by({})", start_str, end_str, step_str)
            }
            Expr::Cast(expr, typ) => {
                let expr_str = self.transpile_expr(expr);
                let typ_str = self.transpile_type(typ);
                format!("({} as {})", expr_str, typ_str)
            }
            Expr::ViewAs(expr, typ) => {
                let expr_str = self.transpile_expr(expr);
                let typ_str = self.transpile_type(typ);
                // In Rust, we can use transmute or reinterpret casts
                format!(
                    "unsafe {{ std::mem::transmute::<_, {}>({}) }}",
                    typ_str, expr_str
                )
            }
            Expr::Bind(expr, typ) => {
                let expr_str = self.transpile_expr(expr);
                let typ_str = self.transpile_type(typ);
                format!("{}::new({})", typ_str, expr_str)
            }
            Expr::Lambda(params, returns, body) => {
                let params_str: Vec<String> = params
                    .iter()
                    .map(|p| format!("{}: {}", p.name, self.transpile_type(&p.typ)))
                    .collect();

                let return_str = if returns.len() == 1 {
                    format!(" -> {}", self.transpile_type(&returns[0].typ))
                } else if returns.len() > 1 {
                    let ret_types: Vec<_> = returns
                        .iter()
                        .map(|r| self.transpile_type(&r.typ))
                        .collect();
                    format!(" -> ({})", ret_types.join(", "))
                } else {
                    String::new()
                };

                format!(
                    "|{}|{}{{{}}}",
                    params_str.join(", "),
                    return_str,
                    self.transpile_statement(body)
                )
            }
            Expr::Tuple(exprs) => {
                let exprs_str: Vec<_> = exprs.iter().map(|e| self.transpile_expr(e)).collect();
                format!("({})", exprs_str.join(", "))
            }
            Expr::Array(exprs) => {
                let exprs_str: Vec<_> = exprs
                    .iter()
                    .map(|e| match e {
                        Expr::Literal(Literal::String(s)) => {
                            format!("\"{}\".to_string()", s.escape_default())
                        }
                        _ => self.transpile_expr(e),
                    })
                    .collect();
                format!("vec![{}]", exprs_str.join(", "))
            }
            Expr::Vector(exprs, typ) => {
                let exprs_str: Vec<_> = exprs.iter().map(|e| self.transpile_expr(e)).collect();
                if let Some(t) = typ {
                    format!(
                        "vec!{} as Vec<{}>",
                        exprs_str.join(", "),
                        self.transpile_type(t)
                    )
                } else {
                    format!("vec![{}]", exprs_str.join(", "))
                }
            }
            Expr::List(exprs, _typ) => {
                let exprs_str: Vec<_> = exprs.iter().map(|e| self.transpile_expr(e)).collect();
                format!(
                    "LinkedList::from_iter([{}].iter().cloned())",
                    exprs_str.join(", ")
                )
            }
            Expr::Set(exprs, _typ) => {
                let exprs_str: Vec<_> = exprs.iter().map(|e| self.transpile_expr(e)).collect();
                format!(
                    "HashSet::from_iter([{}].iter().cloned())",
                    exprs_str.join(", ")
                )
            }
            Expr::Dict(pairs, _types) => {
                let pairs_str: Vec<_> = pairs
                    .iter()
                    .map(|(k, v)| {
                        format!("({}, {})", self.transpile_expr(k), self.transpile_expr(v))
                    })
                    .collect();

                format!(
                    "HashMap::from_iter([{}].iter().cloned())",
                    pairs_str.join(", ")
                )
            }
            Expr::Struct(name, fields) => {
                let fields_str: Vec<_> = fields
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, self.transpile_expr(v)))
                    .collect();
                format!("{} {{ {} }}", name, fields_str.join(", "))
            }
            Expr::IfExpr(cond, then, els) => {
                let cond_str = self.transpile_expr(cond);
                let then_str = self.transpile_expr(then);
                let els_str = self.transpile_expr(els);
                format!("if {} {{ {} }} else {{ {} }}", cond_str, then_str, els_str)
            }
            Expr::Stream(left, op, right) => {
                let left_str = self.transpile_expr(left);
                let right_str = self.transpile_expr(right);
                match op {
                    StreamOp::ForEach => {
                        format!("{}.iter().map(|x| {}).collect()", left_str, right_str)
                    }
                    StreamOp::Filter => {
                        format!("{}.iter().filter(|x| {}).collect()", left_str, right_str)
                    }
                    StreamOp::Reduce => {
                        format!("{}.iter().fold(None, |acc, x| {})", left_str, right_str)
                    }
                    StreamOp::Flatten => format!("{}.iter().flatten().collect()", left_str),
                    StreamOp::Group => format!("{}.chunks({}).collect()", left_str, right_str),
                }
            }
            Expr::Pipe(left, right) => {
                let left_str = self.transpile_expr(left);
                match &**right {
                    Expr::Call(func, args) => {
                        let func_str = self.transpile_expr(func);
                        let mut args_str = Vec::with_capacity(args.len() + 1);
                        args_str.push(left_str);
                        args_str.extend(args.iter().map(|arg| self.transpile_expr(arg)));
                        if let Expr::Identifier(func_name) = &**func {
                            args_str = self.adapt_call_args_for_function(func_name, args_str);
                        }
                        format!("{}({})", func_str, args_str.join(", "))
                    }
                    _ => {
                        let right_str = self.transpile_expr(right);
                        format!("{}({})", right_str, left_str)
                    }
                }
            }
            Expr::Group(container, size) => {
                let container_str = self.transpile_expr(container);
                let size_str = self.transpile_expr(size);
                format!("{}.chunks({}).collect()", container_str, size_str)
            }
            Expr::Or(left, right) => {
                let left_str = self.transpile_expr(left);
                let right_str = self.transpile_expr(right);
                format!("{}.unwrap_or({})", left_str, right_str)
            }
            Expr::Is(expr, typ) => {
                let expr_str = self.transpile_expr(expr);
                let typ_str = self.transpile_type(typ);
                format!("{} is {}", expr_str, typ_str)
            }
            Expr::As(expr, typ, name) => {
                let expr_str = self.transpile_expr(expr);
                let typ_str = self.transpile_type(typ);
                format!(
                    "if let {} = {} {{ /* {} = ... */ }}",
                    typ_str, expr_str, name
                )
            }
            Expr::TypeOf(expr) => {
                let expr_str = self.transpile_expr(expr);
                format!("std::any::type_name::<{}>()", expr_str)
            }
            Expr::New(name, args) => {
                let args_str: Vec<_> = args.iter().map(|arg| self.transpile_expr(arg)).collect();
                format!("{}::new({})", name, args_str.join(", "))
            }
            Expr::Length(expr) => {
                let expr_str = self.transpile_expr(expr);
                format!("{}.len()", expr_str)
            }
        }
    }

    fn transpile_statement(&mut self, stmt: &Statement) -> String {
        match stmt {
            Statement::Block(stmts) => {
                let mut result = String::new();
                result.push_str("{\n");
                self.push_scope();
                self.indent();
                for stmt in stmts {
                    result.push_str(&self.transpile_statement(stmt));
                }
                self.dedent();
                self.pop_scope();
                result.push_str("}\n");
                result
            }
            Statement::Expr(expr) => {
                if let Expr::BinaryOp(left, BinaryOp::Assign, right) = expr
                    && let Expr::Identifier(name) = &**left
                {
                    let rhs = self.transpile_expr(right);
                    if self.is_declared(name) {
                        return format!("{} = {};\n", name, rhs);
                    }
                    self.declare_var(name);
                    return format!("let mut {} = {};\n", name, rhs);
                }
                let expr_str = self.transpile_expr(expr);
                format!("{};\n", expr_str)
            }
            Statement::VariableDecl(decl) => {
                let typ_str = self.transpile_type(&decl.typ);
                let modifier = if let Some(modifier) = &decl.modifier {
                    self.transpile_memory_modifier(modifier)
                } else {
                    ""
                };

                if let Some(init) = &decl.initializer {
                    let init_str = self.transpile_expr(init);
                    self.declare_var(&decl.name);
                    format!(
                        "let {}: {}{} = {};\n",
                        decl.name, modifier, typ_str, init_str
                    )
                } else {
                    self.declare_var(&decl.name);
                    format!("let {}: {}{};\n", decl.name, modifier, typ_str)
                }
            }
            Statement::If(cond, then, els) => {
                let cond_str = self.transpile_expr(cond);
                let then_str = self.transpile_statement(then);
                let mut result = format!("if {} {}", cond_str, then_str);

                if let Some(els_stmt) = els {
                    let els_str = self.transpile_statement(els_stmt);
                    result.push_str(&format!("else {}", els_str));
                }
                result
            }
            Statement::For(var, _typ, _modifier, iter, body) => {
                let iter_str = self.transpile_expr(iter);
                self.push_scope();
                self.declare_var(var);
                let body_str = self.transpile_statement(body);
                self.pop_scope();
                format!("for {} in {} {}", var, iter_str, body_str)
            }
            Statement::While(cond, body) => {
                let cond_str = self.transpile_expr(cond);
                let body_str = self.transpile_statement(body);
                format!("while {} {}", cond_str, body_str)
            }
            Statement::Until(cond, body) => {
                let cond_str = self.transpile_expr(cond);
                let body_str = self.transpile_statement(body);
                format!("while !{} {}", cond_str, body_str)
            }
            Statement::DoWhile(body, cond) => {
                let body_str = self.transpile_statement(body);
                let cond_str = self.transpile_expr(cond);
                format!("loop {{ {} if !{} {{ break; }} }}\n", body_str, cond_str)
            }
            Statement::DoUntil(body, cond) => {
                let body_str = self.transpile_statement(body);
                let cond_str = self.transpile_expr(cond);
                format!("loop {{ {} if {} {{ break; }} }}\n", body_str, cond_str)
            }
            Statement::Return(expr) => {
                if let Some(expr) = expr {
                    let expr_str = self.transpile_expr(expr);
                    format!("return {};\n", expr_str)
                } else {
                    "return;\n".to_string()
                }
            }
            Statement::Match(match_stmt) => {
                let mut result = String::new();

                let expr_str = if let Some((expr, _name)) = &match_stmt.expr {
                    self.transpile_expr(expr)
                } else {
                    "()".to_string()
                };
                result.push_str(&format!("match {} {{\n", expr_str));

                let mut has_wildcard = false;
                for case in &match_stmt.cases {
                    match &case.pattern {
                        MatchPattern::Test(expr) => {
                            let pattern_str = self.transpile_expr(expr);
                            result.push_str(&format!(
                                "    {} => {{ {} }},\n",
                                pattern_str,
                                self.transpile_expr(&case.body)
                            ));
                        }
                        MatchPattern::TypeCheck(_, _) => {
                            has_wildcard = true;
                            result.push_str(&format!(
                                "    _ => {{ {} }},\n",
                                self.transpile_expr(&case.body)
                            ));
                        }
                        MatchPattern::Wildcard => {
                            has_wildcard = true;
                            result.push_str(&format!(
                                "    _ => {{ {} }},\n",
                                self.transpile_expr(&case.body)
                            ));
                        }
                    }
                }
                if !has_wildcard {
                    result.push_str("    _ => {},\n");
                }
                result.push_str("}\n");
                result
            }
            Statement::Break => "break;\n".to_string(),
            Statement::Continue => "continue;\n".to_string(),
            Statement::Empty => ";\n".to_string(),
        }
    }

    fn transpile_function(&mut self, func: &Function) -> String {
        self.current_function = Some(func.name.clone());
        self.scopes.clear();
        self.push_scope();
        for p in &func.parameters {
            self.declare_var(&p.name);
        }
        if let Some(vararg) = &func.vararg {
            self.declare_var(&vararg.name);
        }

        let mut result = String::new();

        // Handle attributes
        for attr in &func.attributes {
            if attr.name == "cast" {
                result.push_str("#[cast]\n");
            } else if attr.name == "async" {
                result.push_str("async ");
            }
        }

        // Function signature
        result.push_str("fn ");
        result.push_str(&func.name);

        // Generics
        if !func.generics.is_empty() {
            result.push('<');
            let generic_strs: Vec<_> = func
                .generics
                .iter()
                .map(|g| {
                    let constraints: Vec<_> = g
                        .constraints
                        .iter()
                        .map(|c| {
                            match c {
                                Constraint::FixedSized => "Sized",
                                Constraint::DynamicSized => "!Sized",
                                Constraint::Signed => "Signed",
                                Constraint::Unsigned => "Unsigned",
                                Constraint::Integer => "Integer",
                                Constraint::Float => "Float",
                                Constraint::Complex => "Complex",
                                Constraint::Iterable(_) => "IntoIterator",
                                Constraint::Castable(_) => "Into",
                                Constraint::Viewable(_) => "AsRef",
                                Constraint::Composed(_) => "Deref",
                                Constraint::Extends(name) => name,
                            }
                            .to_string()
                        })
                        .collect();
                    if constraints.is_empty() {
                        g.name.clone()
                    } else {
                        format!("{}: {}", g.name, constraints.join(" + "))
                    }
                })
                .collect();
            result.push_str(&generic_strs.join(", "));
            result.push('>');
        }

        // Parameters
        result.push('(');
        let mut param_strs: Vec<_> = func
            .parameters
            .iter()
            .map(|p| {
                let modifier = self.transpile_memory_modifier(&p.modifier);
                format!("{}: {}{}", p.name, modifier, self.transpile_type(&p.typ))
            })
            .collect();
        if let Some(vararg) = &func.vararg {
            param_strs.push(format!(
                "{}: Vec<{}>",
                vararg.name,
                self.transpile_type(&vararg.typ)
            ));
        }
        result.push_str(&param_strs.join(", "));
        result.push(')');

        let is_main = func.name == "main";

        // Return type
        if !is_main && !func.returns.is_empty() {
            if func.returns.len() == 1 {
                result.push_str(&format!(
                    " -> {}",
                    self.transpile_type(&func.returns[0].typ)
                ));
            } else {
                let return_types: Vec<_> = func
                    .returns
                    .iter()
                    .map(|r| self.transpile_type(&r.typ))
                    .collect();
                result.push_str(&format!(" -> ({})", return_types.join(", ")));
            }
        }

        // Body
        if let Statement::Block(stmts) = &func.body {
            result.push_str(" {\n");

            // Out-parameter locals
            for ret in &func.returns {
                let typ = self.transpile_type(&ret.typ);
                let default = self.default_value_for_type(&ret.typ);
                self.declare_var(&ret.name);
                result.push_str(&format!("let mut {}: {} = {};\n", ret.name, typ, default));
            }

            for stmt in stmts {
                result.push_str(&self.transpile_statement(stmt));
            }

            if !is_main && !func.returns.is_empty() {
                if func.returns.len() == 1 {
                    result.push_str(&format!("{}\n", func.returns[0].name));
                } else {
                    let names: Vec<_> = func.returns.iter().map(|r| r.name.clone()).collect();
                    result.push_str(&format!("({})\n", names.join(", ")));
                }
            }

            result.push_str("}\n");
        } else {
            result.push(' ');
            result.push_str(&self.transpile_statement(&func.body));
        }

        self.current_function = None;
        self.pop_scope();
        result
    }

    pub fn transpile_program(
        &mut self,
        functions: Vec<Function>,
        type_defs: Vec<TypeDef>,
    ) -> String {
        let mut result = String::new();
        let mut struct_defs: HashMap<String, Vec<StructField>> = HashMap::new();
        self.function_varargs.clear();
        self.function_signatures.clear();
        self.allowed_member_calls.clear();

        // Add necessary imports.
        result.push_str("use std::collections::{HashMap, HashSet, LinkedList};\n");
        result.push_str("use std::any::Any;\n");
        result.push_str("use std::rc::Rc;\n");
        result.push_str("use std::cell::RefCell;\n");
        result.push_str("type Error = String;\n\n");

        // Register type aliases
        for type_def in &type_defs {
            match type_def {
                TypeDef::Alias(name, typ) => {
                    self.type_aliases.insert(name.clone(), typ.clone());
                }
                TypeDef::Struct { name, .. } => {
                    self.type_aliases
                        .insert(name.clone(), Type::Struct(name.clone()));
                }
                TypeDef::MethodMap { name, .. } => {
                    self.type_aliases
                        .insert(name.clone(), Type::MethodMap(name.clone()));
                }
            }
        }
        for type_def in &type_defs {
            if let TypeDef::MethodMap { methods, .. } = type_def {
                for method in methods {
                    self.allowed_member_calls.insert(method.name.clone());
                }
            }
        }

        // Emit type definitions
        for type_def in &type_defs {
            match type_def {
                TypeDef::Alias(name, typ) => {
                    let typ_str = self.transpile_type(typ);
                    result.push_str(&format!("pub type {} = {};\n\n", name, typ_str));
                }
                TypeDef::Struct { name, fields } => {
                    struct_defs.insert(name.clone(), fields.clone());
                    result.push_str(&format!("pub struct {} {{\n", name));
                    for field in fields {
                        let field_type = self.transpile_type(&field.typ);
                        result.push_str(&format!("    pub {}: {},\n", field.name, field_type));
                    }
                    result.push_str("}\n\n");
                }
                TypeDef::MethodMap {
                    name,
                    binds,
                    methods,
                } => {
                    let bind_names: Vec<String> = binds
                        .iter()
                        .map(|t| match t {
                            Type::Named(n) | Type::Struct(n) => n.clone(),
                            _ => self.transpile_type(t),
                        })
                        .collect();
                    if !bind_names.is_empty() {
                        result.push_str(&format!("// binds {}\n", bind_names.join(", ")));
                    }

                    // If all bound structs have the same field shape, use that as storage type.
                    let mut common_fields: Option<Vec<StructField>> = None;
                    if !bind_names.is_empty() {
                        let mut ok = true;
                        for b in &bind_names {
                            if let Some(fields) = struct_defs.get(b) {
                                if let Some(current) = &common_fields {
                                    if current.len() != fields.len() {
                                        ok = false;
                                        break;
                                    }
                                    for (l, r) in current.iter().zip(fields.iter()) {
                                        let lt = self.transpile_type(&l.typ);
                                        let rt = self.transpile_type(&r.typ);
                                        if l.name != r.name || lt != rt {
                                            ok = false;
                                            break;
                                        }
                                    }
                                } else {
                                    common_fields = Some(fields.clone());
                                }
                            } else {
                                ok = false;
                                break;
                            }
                            if !ok {
                                break;
                            }
                        }
                        if !ok {
                            common_fields = None;
                        }
                    }

                    let storage_type = if let Some(fields) = &common_fields {
                        let storage_name = format!("{}Storage", name);
                        result.push_str(&format!("pub struct {} {{\n", storage_name));
                        for f in fields {
                            let t = self.transpile_type(&f.typ);
                            result.push_str(&format!("    pub {}: {},\n", f.name, t));
                        }
                        result.push_str("}\n\n");
                        storage_name
                    } else {
                        "Box<dyn Any>".to_string()
                    };

                    result.push_str(&format!("pub struct {} {{\n", name));
                    result.push_str(&format!("    pub this: {},\n", storage_type));
                    result.push_str("}\n\n");

                    result.push_str(&format!("impl {} {{\n", name));
                    for method in methods {
                        let mut param_strs: Vec<String> = method
                            .parameters
                            .iter()
                            .map(|p| match &p.typ {
                                Type::String => format!("{}: &str", p.name),
                                _ => {
                                    let modifier = self.transpile_memory_modifier(&p.modifier);
                                    format!(
                                        "{}: {}{}",
                                        p.name,
                                        modifier,
                                        self.transpile_type(&p.typ)
                                    )
                                }
                            })
                            .collect();
                        if method.name != "new" {
                            param_strs.insert(0, "&mut self".to_string());
                        }

                        let ret_str = if method.name == "new" {
                            format!(" -> {}", name)
                        } else if method.returns.is_empty() {
                            String::new()
                        } else if method.returns.len() == 1 {
                            format!(" -> {}", self.transpile_type(&method.returns[0].typ))
                        } else {
                            let return_types: Vec<_> = method
                                .returns
                                .iter()
                                .map(|r| self.transpile_type(&r.typ))
                                .collect();
                            format!(" -> ({})", return_types.join(", "))
                        };
                        result.push_str(&format!(
                            "    pub fn {}({}){} {{\n",
                            method.name,
                            param_strs.join(", "),
                            ret_str
                        ));

                        if let Some(raw_body) = &method.raw_body
                            && !raw_body.is_empty()
                        {
                            result.push_str(&format!("        // lametta: {}\n", raw_body));
                        }

                        if method.name == "new" {
                            if let Some(fields) = &common_fields {
                                let init_fields: Vec<String> = fields
                                    .iter()
                                    .map(|f| {
                                        if method.parameters.iter().any(|p| p.name == f.name) {
                                            if matches!(f.typ, Type::String) {
                                                format!("{}: {}.to_string()", f.name, f.name)
                                            } else {
                                                format!("{}: {}", f.name, f.name)
                                            }
                                        } else {
                                            let dv = self.default_value_for_type(&f.typ);
                                            format!("{}: {}", f.name, dv)
                                        }
                                    })
                                    .collect();
                                result.push_str(&format!(
                                    "        let storage = {} {{ {} }};\n",
                                    storage_type,
                                    init_fields.join(", ")
                                ));
                                result.push_str(&format!("        {} {{ this: storage }}\n", name));
                            } else {
                                result.push_str(&format!(
                                    "        {} {{ this: Box::new(()) }}\n",
                                    name
                                ));
                            }
                        } else if method.returns.is_empty() {
                            if let Some(raw) = &method.raw_body {
                                let expr = self.adjust_stringy_ops(
                                    self.normalize_raw_expr(raw).trim_end_matches(';').trim(),
                                    &common_fields,
                                );
                                if !expr.is_empty() {
                                    result.push_str(&format!("        {};\n", expr));
                                } else {
                                    result.push_str(
                                        "        // TODO: generic methodmap body transpilation\n",
                                    );
                                }
                            } else {
                                result.push_str(
                                    "        // TODO: generic methodmap body transpilation\n",
                                );
                            }
                        } else if method.returns.len() == 1 {
                            if let Some(raw) = &method.raw_body {
                                let ret_name = &method.returns[0].name;
                                let normalized = self.normalize_raw_expr(raw);
                                if let Some((lhs, rhs)) = normalized.split_once('=') {
                                    if lhs.trim() == ret_name {
                                        let rhs_expr = self.adjust_stringy_ops(
                                            rhs.trim().trim_end_matches(';').trim(),
                                            &common_fields,
                                        );
                                        result.push_str(&format!("        {}\n", rhs_expr));
                                    } else {
                                        let dv =
                                            self.default_value_for_type(&method.returns[0].typ);
                                        result.push_str(&format!("        {}\n", dv));
                                    }
                                } else {
                                    let dv = self.default_value_for_type(&method.returns[0].typ);
                                    result.push_str(&format!("        {}\n", dv));
                                }
                            } else {
                                let dv = self.default_value_for_type(&method.returns[0].typ);
                                result.push_str(&format!("        {}\n", dv));
                            }
                        } else {
                            let dvs: Vec<_> = method
                                .returns
                                .iter()
                                .map(|r| self.default_value_for_type(&r.typ))
                                .collect();
                            result.push_str(&format!("        ({})\n", dvs.join(", ")));
                        }

                        result.push_str("    }\n");
                    }
                    result.push_str("}\n\n");
                }
            }
        }

        // Register function signatures for vararg call lowering.
        for func in &functions {
            self.function_signatures
                .insert(func.name.clone(), func.parameters.clone());
            if func.vararg.is_some() {
                self.function_varargs
                    .insert(func.name.clone(), func.parameters.len());
            }
        }

        // Transpile functions
        for func in functions {
            result.push_str(&self.transpile_function(&func));
            result.push('\n');
        }

        result
    }
}
