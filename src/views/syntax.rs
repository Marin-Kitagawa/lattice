//! Small dependency-free syntax highlighter for fenced code blocks in notes.
//! It is a tokenizer, not a parser: enough to colour keywords, types, strings,
//! numbers, comments, functions, macros and markup cleanly for common
//! languages, with a graceful plain fallback for unknown languages.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TokenKind {
    Plain,
    Keyword,
    Control,
    Type,
    Literal,
    String,
    Number,
    Comment,
    Function,
    Macro,
    Property,
    Tag,
    Operator,
    Punctuation,
    Variable,
}

struct Lines {
    rows: Vec<Vec<(String, TokenKind)>>,
}

impl Lines {
    fn new() -> Self {
        Self {
            rows: vec![Vec::new()],
        }
    }

    fn push(&mut self, kind: TokenKind, text: &str) {
        if text.is_empty() {
            return;
        }
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut first = true;
        for part in normalized.split('\n') {
            if !first {
                self.rows.push(Vec::new());
            }
            first = false;
            if part.is_empty() {
                continue;
            }
            let cur = self.rows.last_mut().unwrap();
            if let Some((last, last_kind)) = cur.last_mut() {
                if *last_kind == kind {
                    last.push_str(part);
                    continue;
                }
            }
            cur.push((part.to_string(), kind));
        }
    }

    fn push_chars(&mut self, kind: TokenKind, chars: &[char]) {
        if chars.is_empty() {
            return;
        }
        let text: String = chars.iter().collect();
        self.push(kind, &text);
    }
}

struct Spec {
    line_comments: &'static [&'static str],
    block_comments: &'static [(&'static str, &'static str)],
    quotes: &'static [char],
    backtick: bool,
    triple_quotes: bool,
    keywords: &'static [&'static str],
    controls: &'static [&'static str],
    types: &'static [&'static str],
    literals: &'static [&'static str],
    upper_type: bool,
    dollar_vars: bool,
    at_decorator: bool,
    preprocessor: bool,
    rust_attr: bool,
    rust_lifetime: bool,
    property_colon: bool,
    case_insensitive: bool,
    functions: bool,
    macro_bang: bool,
    shell_commands: bool,
}

impl Spec {
    fn base() -> Self {
        Self {
            line_comments: &[],
            block_comments: &[],
            quotes: &['"', '\''],
            backtick: false,
            triple_quotes: false,
            keywords: &[],
            controls: &[],
            types: &[],
            literals: &[],
            upper_type: false,
            dollar_vars: false,
            at_decorator: false,
            preprocessor: false,
            rust_attr: false,
            rust_lifetime: false,
            property_colon: false,
            case_insensitive: false,
            functions: true,
            macro_bang: false,
            shell_commands: false,
        }
    }
}

/// Highlight `code` for `lang`. The result mirrors `code.split('\n')`: one
/// token list per source line, with exact spacing preserved in plain tokens.
pub(crate) fn highlight(code: &str, lang: &str) -> Vec<Vec<(String, TokenKind)>> {
    let key = lang
        .trim()
        .trim_start_matches('{')
        .trim_end_matches('}')
        .trim_start_matches('.')
        .split(|ch: char| ch.is_whitespace() || ch == ',' || ch == ';')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let source_lines = code.split('\n').count().max(1);
    let mut rows = match key.as_str() {
        "" => None,
        "rust" | "rs" => Some(scan_generic(code, &spec_rust())),
        "python" | "py" | "python3" | "py3" => Some(scan_generic(code, &spec_python())),
        "javascript" | "js" | "jsx" | "mjs" | "cjs" | "node" => {
            Some(scan_generic(code, &spec_js()))
        }
        "typescript" | "ts" | "tsx" | "mts" | "cts" => Some(scan_generic(code, &spec_ts())),
        "c" | "h" => Some(scan_generic(code, &spec_c())),
        "cpp" | "c++" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => {
            Some(scan_generic(code, &spec_cpp()))
        }
        "java" => Some(scan_generic(code, &spec_java())),
        "csharp" | "cs" | "c#" => Some(scan_generic(code, &spec_csharp())),
        "kotlin" | "kt" | "kts" => Some(scan_generic(code, &spec_kotlin())),
        "swift" => Some(scan_generic(code, &spec_swift())),
        "dart" => Some(scan_generic(code, &spec_dart())),
        "go" | "golang" => Some(scan_generic(code, &spec_go())),
        "zig" => Some(scan_generic(code, &spec_zig())),
        "php" => Some(scan_generic(code, &spec_php())),
        "ruby" | "rb" => Some(scan_generic(code, &spec_ruby())),
        "lua" => Some(scan_generic(code, &spec_lua())),
        "bash" | "sh" | "shell" | "zsh" | "fish" | "console" | "terminal" => {
            Some(scan_generic(code, &spec_shell()))
        }
        "powershell" | "ps1" | "pwsh" => Some(scan_generic(code, &spec_powershell())),
        "bat" | "batch" | "cmd" => Some(scan_generic(code, &spec_batch())),
        "json" | "jsonc" | "json5" => Some(scan_json(code, true)),
        "yaml" | "yml" | "toml" | "ini" | "cfg" | "conf" | "properties" | "env" | "dotenv" => {
            Some(scan_config(code, &key))
        }
        "sql" | "sqlite" | "postgres" | "postgresql" | "mysql" | "mariadb" | "plsql" => {
            Some(scan_generic(code, &spec_sql()))
        }
        "html" | "htm" | "xml" | "svg" | "xhtml" | "vue" | "svelte" | "plist" => {
            Some(scan_markup(code))
        }
        "css" => Some(scan_css(code, false)),
        "scss" | "sass" | "less" => Some(scan_css(code, true)),
        "haskell" | "hs" => Some(scan_generic(code, &spec_haskell())),
        "elixir" | "ex" | "exs" => Some(scan_generic(code, &spec_elixir())),
        "erlang" | "erl" => Some(scan_generic(code, &spec_erlang())),
        "r" => Some(scan_generic(code, &spec_r())),
        "julia" | "jl" => Some(scan_generic(code, &spec_julia())),
        "scala" => Some(scan_generic(code, &spec_scala())),
        "dockerfile" | "docker" => Some(scan_generic(code, &spec_dockerfile())),
        "makefile" | "make" | "mk" | "cmake" => Some(scan_generic(code, &spec_make())),
        "diff" | "patch" => Some(scan_diff(code)),
        "markdown" | "md" | "mdx" => Some(scan_markdown(code)),
        "graphql" | "gql" => Some(scan_generic(code, &spec_graphql())),
        "text" | "txt" | "plain" | "plaintext" | "log" | "csv" | "tsv" | "output" => None,
        _ => None,
    };
    if let Some(rows) = rows.as_mut() {
        if rows.len() < source_lines {
            rows.resize(source_lines, Vec::new());
        }
        rows.truncate(source_lines);
        return std::mem::take(rows);
    }
    Vec::new()
}

// ------------------------------------------------------------------ generic

fn starts_with(chars: &[char], i: usize, pat: &str) -> bool {
    let mut idx = i;
    for pc in pat.chars() {
        if idx >= chars.len() || chars[idx] != pc {
            return false;
        }
        idx += 1;
    }
    true
}

fn at_line_start(chars: &[char], i: usize) -> bool {
    let mut idx = i;
    while idx > 0 {
        idx -= 1;
        let ch = chars[idx];
        if ch == '\n' {
            return true;
        }
        if !ch.is_whitespace() {
            return false;
        }
    }
    true
}

fn ident_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

fn ident_continue(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn scan_quoted(chars: &[char], mut i: usize, quote: char, allow_newline: bool) -> usize {
    let n = chars.len();
    i += 1;
    while i < n {
        let ch = chars[i];
        if ch == '\\' {
            i += 2;
            continue;
        }
        if ch == quote {
            return i + 1;
        }
        if ch == '\n' && !allow_newline {
            return i;
        }
        i += 1;
    }
    n
}

fn scan_generic(code: &str, spec: &Spec) -> Vec<Vec<(String, TokenKind)>> {
    let chars: Vec<char> = code.chars().collect();
    let n = chars.len();
    let mut out = Lines::new();
    let mut i = 0usize;

    while i < n {
        let ch = chars[i];
        if ch == '\r' {
            i += 1;
            continue;
        }
        if ch == '\n' {
            out.push(TokenKind::Plain, "\n");
            i += 1;
            continue;
        }
        if ch == ' ' || ch == '\t' {
            let s = i;
            while i < n && (chars[i] == ' ' || chars[i] == '\t') {
                i += 1;
            }
            out.push_chars(TokenKind::Plain, &chars[s..i]);
            continue;
        }

        // rust attributes: #[...] / #![...]
        if spec.rust_attr && ch == '#' {
            let mut j = i + 1;
            if j < n && chars[j] == '!' {
                j += 1;
            }
            if j < n && chars[j] == '[' {
                let s = i;
                let mut depth = 0i32;
                i = j;
                while i < n {
                    match chars[i] {
                        '[' => depth += 1,
                        ']' => {
                            depth -= 1;
                            if depth == 0 {
                                i += 1;
                                break;
                            }
                        }
                        '\n' => break,
                        _ => {}
                    }
                    i += 1;
                }
                out.push_chars(TokenKind::Macro, &chars[s..i]);
                continue;
            }
        }

        // python decorators: @name.path
        if spec.at_decorator && ch == '@' && at_line_start(&chars, i) {
            let s = i;
            i += 1;
            while i < n && (ident_continue(chars[i]) || chars[i] == '.') {
                i += 1;
            }
            out.push_chars(TokenKind::Macro, &chars[s..i]);
            continue;
        }

        // preprocessor lines in C/C++ and similar
        if spec.preprocessor && ch == '#' && at_line_start(&chars, i) {
            let s = i;
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            out.push_chars(TokenKind::Macro, &chars[s..i]);
            continue;
        }

        // block comments first (e.g. Lua --[[ vs --)
        let mut matched_block = false;
        for (open, close) in spec.block_comments {
            if starts_with(&chars, i, open) {
                let s = i;
                i += open.chars().count();
                while i < n && !starts_with(&chars, i, close) {
                    i += 1;
                }
                if i < n {
                    i += close.chars().count();
                }
                out.push_chars(TokenKind::Comment, &chars[s..i]);
                matched_block = true;
                break;
            }
        }
        if matched_block {
            continue;
        }

        // line comments
        let mut matched_line = false;
        for prefix in spec.line_comments {
            if starts_with(&chars, i, prefix) {
                let s = i;
                while i < n && chars[i] != '\n' {
                    i += 1;
                }
                out.push_chars(TokenKind::Comment, &chars[s..i]);
                matched_line = true;
                break;
            }
        }
        if matched_line {
            continue;
        }

        // dollar variables (shell, php, ruby, powershell)
        if spec.dollar_vars && ch == '$' {
            let s = i;
            i += 1;
            if i < n && chars[i] == '{' {
                while i < n && chars[i] != '}' && chars[i] != '\n' {
                    i += 1;
                }
                if i < n && chars[i] == '}' {
                    i += 1;
                }
            } else {
                while i < n && (ident_continue(chars[i]) || chars[i] == '?' || chars[i] == '!' || chars[i] == '#') {
                    i += 1;
                }
            }
            out.push_chars(TokenKind::Variable, &chars[s..i]);
            continue;
        }

        // rust char literals vs lifetimes
        if spec.rust_lifetime && ch == '\'' {
            let is_char_lit = i + 2 < n && (chars[i + 2] == '\'' || chars[i + 1] == '\\');
            if is_char_lit {
                let end = scan_quoted(&chars, i, '\'', false);
                out.push_chars(TokenKind::String, &chars[i..end]);
                i = end;
                continue;
            }
            if i + 1 < n && (chars[i + 1].is_alphabetic() || chars[i + 1] == '_') {
                let s = i;
                i += 1;
                while i < n && ident_continue(chars[i]) {
                    i += 1;
                }
                out.push_chars(TokenKind::Type, &chars[s..i]);
                continue;
            }
        }

        // python triple-quoted strings
        if spec.triple_quotes && (ch == '"' || ch == '\'') {
            let triple = [ch, ch, ch];
            if starts_with(&chars, i, &triple.iter().collect::<String>()) {
                let s = i;
                i += 3;
                while i < n {
                    if chars[i] == '\\' {
                        i += 2;
                        continue;
                    }
                    if chars[i] == ch && i + 2 < n && chars[i + 1] == ch && chars[i + 2] == ch {
                        i += 3;
                        break;
                    }
                    i += 1;
                }
                out.push_chars(TokenKind::String, &chars[s..i]);
                continue;
            }
        }

        // strings
        if spec.quotes.contains(&ch) {
            let allow_newline = (ch == '`' && spec.backtick) || spec.triple_quotes;
            let end = scan_quoted(&chars, i, ch, allow_newline);
            out.push_chars(TokenKind::String, &chars[i..end]);
            i = end;
            continue;
        }

        // numbers
        if ch.is_ascii_digit() || (ch == '.' && i + 1 < n && chars[i + 1].is_ascii_digit()) {
            let s = i;
            if ch == '0' && i + 1 < n && matches!(chars[i + 1], 'x' | 'X' | 'b' | 'B' | 'o' | 'O') {
                i += 2;
                while i < n && (chars[i].is_ascii_hexdigit() || chars[i] == '_') {
                    i += 1;
                }
            } else {
                while i < n && (chars[i].is_ascii_digit() || chars[i] == '_') {
                    i += 1;
                }
                if i + 1 < n && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                    i += 1;
                    while i < n && (chars[i].is_ascii_digit() || chars[i] == '_') {
                        i += 1;
                    }
                }
                if i < n && (chars[i] == 'e' || chars[i] == 'E') {
                    let mut j = i + 1;
                    if j < n && (chars[j] == '+' || chars[j] == '-') {
                        j += 1;
                    }
                    if j < n && chars[j].is_ascii_digit() {
                        i = j;
                        while i < n && (chars[i].is_ascii_digit() || chars[i] == '_') {
                            i += 1;
                        }
                    }
                }
            }
            // numeric suffixes (u32, f64, mL, etc.)
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push_chars(TokenKind::Number, &chars[s..i]);
            continue;
        }

        // identifiers / keywords
        if ident_start(ch) {
            let s = i;
            i += 1;
            while i < n && ident_continue(chars[i]) {
                i += 1;
            }
            let word: String = chars[s..i].iter().collect();
            let lookup = if spec.case_insensitive {
                word.to_ascii_lowercase()
            } else {
                word.clone()
            };
            let is_line_start = at_line_start(&chars, s);
            let mut kind = TokenKind::Plain;
            if spec.macro_bang && i < n && chars[i] == '!' {
                i += 1;
                kind = TokenKind::Macro;
            } else if spec.literals.contains(&lookup.as_str()) {
                kind = TokenKind::Literal;
            } else if spec.controls.contains(&lookup.as_str()) {
                kind = TokenKind::Control;
            } else if spec.keywords.contains(&lookup.as_str()) {
                kind = TokenKind::Keyword;
            } else if spec.types.contains(&lookup.as_str()) {
                kind = TokenKind::Type;
            } else if spec.shell_commands && is_line_start {
                let mut j = i;
                while j < n && chars[j] == ' ' {
                    j += 1;
                }
                if j < n && chars[j] == '=' {
                    kind = TokenKind::Variable;
                } else {
                    kind = TokenKind::Function;
                }
            } else if spec.functions && i < n && chars[i] == '(' {
                kind = TokenKind::Function;
            } else if spec.property_colon {
                let mut j = i;
                while j < n && chars[j] == ' ' {
                    j += 1;
                }
                if j < n && chars[j] == ':' {
                    kind = TokenKind::Property;
                }
            } else if spec.upper_type
                && word.chars().next().is_some_and(|c| c.is_uppercase())
                && word.chars().any(|c| c.is_lowercase())
            {
                kind = TokenKind::Type;
            }
            out.push_chars(kind, &chars[s..i]);
            continue;
        }

        // operators and punctuation
        let two = if i + 1 < n {
            let pair: String = chars[i..i + 2].iter().collect();
            matches!(
                pair.as_str(),
                "==" | "!=" | "<=" | ">=" | "&&" | "||" | "->" | "=>" | "::" | ".." | "?." | "??"
                    | "+=" | "-=" | "*=" | "/=" | ":=" | "++" | "--" | "<<" | ">>" | "**"
            )
        } else {
            false
        };
        let kind = if "+-*/%=<>!&|^~?:".contains(ch) {
            TokenKind::Operator
        } else {
            TokenKind::Punctuation
        };
        let len = if two { 2 } else { 1 };
        out.push_chars(kind, &chars[i..i + len]);
        i += len;
    }
    out.rows
}

// ------------------------------------------------------------- language specs

fn spec_rust() -> Spec {
    Spec {
        line_comments: &["//"],
        block_comments: &[("/*", "*/")],
        quotes: &['"'],
        keywords: &[
            "fn", "let", "mut", "const", "static", "struct", "enum", "trait", "impl", "type",
            "mod", "use", "pub", "crate", "super", "self", "Self", "where", "as", "in", "ref",
            "move", "dyn", "unsafe", "extern", "async", "await", "macro_rules",
        ],
        controls: &[
            "if", "else", "match", "loop", "while", "for", "return", "break", "continue",
            "yield",
        ],
        types: &[
            "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128",
            "usize", "f32", "f64", "bool", "char", "str", "String", "Vec", "Option", "Result",
            "Box", "Rc", "Arc", "Cell", "RefCell", "HashMap", "HashSet", "BTreeMap", "VecDeque",
            "PathBuf", "Path", "Cow", "Pin", "Future", "Send", "Sync", "Copy", "Clone", "Debug",
            "Default", "Display", "Some", "None", "Ok", "Err",
        ],
        literals: &["true", "false"],
        rust_attr: true,
        rust_lifetime: true,
        macro_bang: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_python() -> Spec {
    Spec {
        line_comments: &["#"],
        quotes: &['"', '\''],
        triple_quotes: true,
        keywords: &[
            "and", "or", "not", "in", "is", "lambda", "def", "class", "import", "from", "as",
            "with", "try", "except", "finally", "raise", "assert", "del", "global", "nonlocal",
            "pass", "yield", "async", "await",
        ],
        controls: &[
            "if", "elif", "else", "for", "while", "return", "break", "continue", "match", "case",
        ],
        literals: &["True", "False", "None"],
        types: &[
            "int", "float", "str", "bool", "list", "dict", "set", "tuple", "bytes", "bytearray",
            "frozenset", "complex", "object", "type", "range", "len", "open", "super", "print",
            "self", "cls", "Exception", "ValueError", "TypeError", "KeyError", "IndexError",
            "RuntimeError", "StopIteration",
        ],
        at_decorator: true,
        upper_type: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_js() -> Spec {
    Spec {
        line_comments: &["//"],
        block_comments: &[("/*", "*/")],
        quotes: &['"', '\'', '`'],
        backtick: true,
        keywords: &[
            "let", "const", "var", "function", "class", "extends", "new", "this", "super",
            "import", "export", "from", "default", "as", "async", "await", "yield", "typeof",
            "instanceof", "in", "of", "delete", "void", "with", "debugger", "static", "get",
            "set",
        ],
        controls: &[
            "if", "else", "for", "while", "do", "switch", "case", "break", "continue", "return",
            "try", "catch", "finally", "throw",
        ],
        literals: &["true", "false", "null", "undefined", "NaN", "Infinity"],
        types: &[
            "Array", "Object", "String", "Number", "Boolean", "Function", "Promise", "Map", "Set",
            "WeakMap", "WeakSet", "Date", "RegExp", "Error", "Symbol", "BigInt", "JSON", "Math",
            "console", "window", "document", "globalThis", "process", "module", "exports",
            "require",
        ],
        functions: true,
        ..Spec::base()
    }
}

fn spec_ts() -> Spec {
    let mut spec = spec_js();
    spec.keywords = &[
        "let", "const", "var", "function", "class", "extends", "new", "this", "super", "import",
        "export", "from", "default", "as", "async", "await", "yield", "typeof", "instanceof",
        "in", "of", "delete", "void", "with", "debugger", "static", "get", "set", "interface",
        "type", "enum", "namespace", "declare", "abstract", "implements", "public", "private",
        "protected", "readonly", "override", "keyof", "infer", "is", "asserts", "satisfies",
    ];
    spec.types = &[
        "string", "number", "boolean", "any", "unknown", "never", "void", "object", "symbol",
        "bigint", "Array", "Object", "String", "Number", "Boolean", "Function", "Promise", "Map",
        "Set", "Date", "RegExp", "Error", "JSON", "Math", "console", "window", "document",
        "globalThis", "process", "Record", "Partial", "Required", "Readonly", "Pick", "Omit",
    ];
    spec.upper_type = true;
    spec
}

fn spec_c() -> Spec {
    Spec {
        line_comments: &["//"],
        block_comments: &[("/*", "*/")],
        quotes: &['"', '\''],
        keywords: &[
            "auto", "const", "static", "extern", "register", "volatile", "inline", "typedef",
            "struct", "union", "enum", "sizeof", "restrict", "_Atomic",
        ],
        controls: &[
            "if", "else", "for", "while", "do", "switch", "case", "default", "return", "goto",
            "break", "continue",
        ],
        literals: &["true", "false", "NULL"],
        types: &[
            "void", "char", "short", "int", "long", "float", "double", "signed", "unsigned",
            "bool", "_Bool", "size_t", "ssize_t", "ptrdiff_t", "int8_t", "int16_t", "int32_t",
            "int64_t", "uint8_t", "uint16_t", "uint32_t", "uint64_t", "FILE", "uint", "ulong",
        ],
        preprocessor: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_cpp() -> Spec {
    let mut spec = spec_c();
    spec.keywords = &[
        "auto", "const", "constexpr", "consteval", "constinit", "static", "extern", "mutable",
        "volatile", "inline", "typedef", "using", "namespace", "template", "typename", "class",
        "struct", "union", "enum", "public", "private", "protected", "virtual", "override",
        "final", "friend", "explicit", "operator", "new", "delete", "this", "sizeof", "typeid",
        "decltype", "concept", "requires", "noexcept", "co_await", "co_return", "co_yield",
        "thread_local", "alignas", "alignof", "static_assert",
    ];
    spec.types = &[
        "void", "char", "short", "int", "long", "float", "double", "signed", "unsigned", "bool",
        "wchar_t", "char8_t", "char16_t", "char32_t", "size_t", "ssize_t", "int8_t", "int16_t",
        "int32_t", "int64_t", "uint8_t", "uint16_t", "uint32_t", "uint64_t", "std", "string",
        "string_view", "vector", "map", "unordered_map", "set", "unordered_set", "pair",
        "tuple", "unique_ptr", "shared_ptr", "weak_ptr", "optional", "variant", "span",
        "array", "deque", "cout", "cin", "cerr", "endl", "printf", "scanf", "malloc", "free",
    ];
    spec.upper_type = true;
    spec
}

fn spec_java() -> Spec {
    Spec {
        line_comments: &["//"],
        block_comments: &[("/*", "*/")],
        keywords: &[
            "public", "private", "protected", "class", "interface", "enum", "record", "extends",
            "implements", "package", "import", "abstract", "final", "static", "synchronized",
            "volatile", "transient", "native", "strictfp", "new", "this", "super", "instanceof",
            "assert", "var", "sealed", "permits", "non-sealed",
        ],
        controls: &[
            "if", "else", "for", "while", "do", "switch", "case", "default", "break", "continue",
            "return", "try", "catch", "finally", "throw", "throws", "yield",
        ],
        literals: &["true", "false", "null"],
        types: &[
            "boolean", "byte", "char", "short", "int", "long", "float", "double", "void",
            "String", "Object", "Integer", "Long", "Double", "Float", "Boolean", "Character",
            "List", "ArrayList", "Map", "HashMap", "Set", "HashSet", "Optional", "Stream",
            "System", "Math", "Thread", "Exception", "RuntimeException", "Override",
        ],
        upper_type: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_csharp() -> Spec {
    let mut spec = spec_java();
    spec.keywords = &[
        "using", "namespace", "class", "interface", "struct", "record", "enum", "public",
        "private", "protected", "internal", "static", "readonly", "const", "abstract", "sealed",
        "virtual", "override", "async", "await", "new", "this", "base", "partial", "ref", "out",
        "in", "params", "is", "as", "typeof", "sizeof", "nameof", "delegate", "event", "operator",
        "implicit", "explicit", "init", "get", "set", "value", "required", "file", "global",
    ];
    spec.controls = &[
        "if", "else", "for", "foreach", "while", "do", "switch", "case", "default", "break",
        "continue", "return", "try", "catch", "finally", "throw", "lock", "fixed", "checked",
        "unchecked", "yield", "goto", "when",
    ];
    spec.literals = &["true", "false", "null"];
    spec.types = &[
        "bool", "byte", "sbyte", "char", "short", "ushort", "int", "uint", "long", "ulong",
        "float", "double", "decimal", "string", "object", "void", "dynamic", "var", "nint",
        "nuint", "String", "Object", "Int32", "Int64", "Double", "Decimal", "Boolean", "List",
        "Dictionary", "HashSet", "Task", "Span", "Console", "Math", "Exception", "IEnumerable",
    ];
    spec
}

fn spec_kotlin() -> Spec {
    let mut spec = spec_java();
    spec.keywords = &[
        "package", "import", "class", "interface", "object", "companion", "data", "sealed",
        "enum", "fun", "val", "var", "lateinit", "open", "final", "abstract", "override",
        "private", "protected", "public", "internal", "suspend", "inline", "noinline",
        "crossinline", "reified", "operator", "infix", "tailrec", "external", "const", "annotation",
        "typealias", "init", "constructor", "this", "super", "as", "is", "in", "out", "where",
        "by", "get", "set",
    ];
    spec.controls = &[
        "if", "else", "when", "for", "while", "do", "break", "continue", "return", "try", "catch",
        "finally", "throw",
    ];
    spec.literals = &["true", "false", "null"];
    spec.types = &[
        "Unit", "Nothing", "Any", "String", "Int", "Long", "Short", "Byte", "Float", "Double",
        "Boolean", "Char", "Array", "List", "MutableList", "Map", "MutableMap", "Set",
        "MutableSet", "Pair", "Triple", "Sequence", "Collection", "Iterable", "Result",
    ];
    spec
}

fn spec_swift() -> Spec {
    let mut spec = spec_java();
    spec.keywords = &[
        "import", "class", "struct", "enum", "protocol", "extension", "actor", "func", "let",
        "var", "static", "mutating", "nonmutating", "override", "final", "open", "public",
        "private", "fileprivate", "internal", "associatedtype", "typealias", "init", "deinit",
        "self", "Self", "super", "weak", "unowned", "lazy", "inout", "some", "any", "async",
        "await", "throws", "rethrows", "in", "as", "is", "where", "willSet", "didSet", "get",
        "set", "convenience", "required", "dynamic", "indirect", "nonisolated",
    ];
    spec.controls = &[
        "if", "else", "guard", "switch", "case", "default", "for", "while", "repeat", "break",
        "continue", "return", "fallthrough", "defer", "do", "try", "catch", "throw",
    ];
    spec.literals = &["true", "false", "nil"];
    spec.types = &[
        "String", "Int", "Int8", "Int16", "Int32", "Int64", "UInt", "Double", "Float", "Bool",
        "Character", "Void", "Any", "AnyObject", "Array", "Dictionary", "Set", "Optional",
        "Result", "Error", "Data", "Date", "URL", "Task",
    ];
    spec
}

fn spec_dart() -> Spec {
    let mut spec = spec_java();
    spec.keywords = &[
        "class", "abstract", "extends", "implements", "with", "mixin", "enum", "extension",
        "typedef", "import", "export", "library", "part", "show", "hide", "as", "is", "in",
        "var", "final", "const", "late", "required", "static", "factory", "covariant", "get",
        "set", "operator", "external", "new", "this", "super", "async", "await", "sync", "yield",
    ];
    spec.controls = &[
        "if", "else", "for", "while", "do", "switch", "case", "default", "break", "continue",
        "return", "try", "catch", "finally", "throw", "rethrow", "assert",
    ];
    spec.literals = &["true", "false", "null"];
    spec.types = &[
        "void", "dynamic", "int", "double", "num", "bool", "String", "Object", "List", "Map",
        "Set", "Iterable", "Future", "Stream", "Duration", "DateTime", "Widget", "BuildContext",
    ];
    spec
}

fn spec_go() -> Spec {
    Spec {
        line_comments: &["//"],
        block_comments: &[("/*", "*/")],
        quotes: &['"', '\'', '`'],
        backtick: true,
        keywords: &[
            "package", "import", "func", "var", "const", "type", "struct", "interface", "map",
            "chan", "go", "defer", "select", "range", "fallthrough", "goto",
        ],
        controls: &[
            "if", "else", "for", "switch", "case", "default", "break", "continue", "return",
        ],
        literals: &["true", "false", "nil", "iota"],
        types: &[
            "bool", "byte", "complex64", "complex128", "error", "float32", "float64", "int",
            "int8", "int16", "int32", "int64", "rune", "string", "uint", "uint8", "uint16",
            "uint32", "uint64", "uintptr", "any", "make", "new", "len", "cap", "append", "copy",
            "delete", "panic", "recover", "print", "println", "fmt",
        ],
        functions: true,
        ..Spec::base()
    }
}

fn spec_zig() -> Spec {
    Spec {
        line_comments: &["//"],
        quotes: &['"', '\''],
        keywords: &[
            "const", "var", "fn", "pub", "export", "extern", "inline", "noinline", "comptime",
            "struct", "enum", "union", "error", "opaque", "test", "usingnamespace", "async",
            "await", "suspend", "resume", "defer", "errdefer", "unreachable", "threadlocal",
            "linksection", "align", "callconv", "nosuspend", "anytype", "anyframe",
        ],
        controls: &[
            "if", "else", "switch", "while", "for", "break", "continue", "return", "catch", "orelse",
        ],
        literals: &["true", "false", "null", "undefined"],
        types: &[
            "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128",
            "usize", "f16", "f32", "f64", "f80", "f128", "bool", "void", "noreturn", "type",
            "anyerror", "comptime_int", "comptime_float",
        ],
        functions: true,
        ..Spec::base()
    }
}

fn spec_php() -> Spec {
    Spec {
        line_comments: &["//", "#"],
        block_comments: &[("/*", "*/")],
        quotes: &['"', '\''],
        keywords: &[
            "function", "class", "interface", "trait", "namespace", "use", "extends",
            "implements", "public", "private", "protected", "static", "const", "var", "new",
            "clone", "instanceof", "insteadof", "as", "fn", "enum", "readonly", "abstract",
            "final", "global", "echo", "print",
        ],
        controls: &[
            "if", "else", "elseif", "endif", "for", "foreach", "endforeach", "while", "endwhile",
            "do", "switch", "case", "default", "break", "continue", "return", "try", "catch",
            "finally", "throw", "goto", "yield", "match",
        ],
        literals: &["true", "false", "null", "TRUE", "FALSE", "NULL"],
        types: &[
            "int", "float", "string", "bool", "array", "object", "callable", "iterable", "void",
            "mixed", "never", "self", "parent", "static",
        ],
        dollar_vars: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_ruby() -> Spec {
    Spec {
        line_comments: &["#"],
        block_comments: &[("=begin", "=end")],
        quotes: &['"', '\'', '`'],
        keywords: &[
            "def", "class", "module", "end", "begin", "rescue", "ensure", "then", "do", "yield",
            "self", "super", "require", "require_relative", "include", "extend", "attr_accessor",
            "attr_reader", "attr_writer", "lambda", "proc", "alias", "undef",
        ],
        controls: &[
            "if", "else", "elsif", "unless", "while", "until", "for", "in", "case", "when",
            "return", "break", "next", "redo", "retry", "raise", "catch", "throw",
        ],
        literals: &["true", "false", "nil"],
        dollar_vars: true,
        functions: true,
        upper_type: true,
        ..Spec::base()
    }
}

fn spec_lua() -> Spec {
    Spec {
        line_comments: &["--"],
        block_comments: &[("--[[", "]]")],
        quotes: &['"', '\''],
        keywords: &[
            "function", "local", "end", "then", "do", "repeat", "until", "in", "and", "or", "not",
        ],
        controls: &["if", "elseif", "else", "for", "while", "return", "break", "goto"],
        literals: &["true", "false", "nil"],
        types: &[
            "string", "table", "math", "io", "os", "print", "pairs", "ipairs", "tonumber",
            "tostring", "require", "setmetatable", "getmetatable", "pcall", "error", "assert",
        ],
        functions: true,
        ..Spec::base()
    }
}

fn spec_shell() -> Spec {
    Spec {
        line_comments: &["#"],
        quotes: &['"', '\'', '`'],
        keywords: &[
            "function", "export", "local", "readonly", "declare", "typeset", "alias", "source",
            "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "until",
            "case", "esac", "select", "time", "coproc", "unset", "shift", "trap", "eval", "exec",
            "exit", "return", "set",
        ],
        literals: &["true", "false"],
        types: &[
            "echo", "printf", "read", "cd", "pwd", "ls", "mkdir", "rm", "cp", "mv", "cat", "grep",
            "sed", "awk", "find", "sudo", "git", "curl", "wget", "chmod", "chown", "env", "test",
        ],
        dollar_vars: true,
        shell_commands: true,
        functions: false,
        ..Spec::base()
    }
}

fn spec_powershell() -> Spec {
    Spec {
        line_comments: &["#"],
        block_comments: &[("<#", "#>")],
        quotes: &['"', '\''],
        keywords: &[
            "param", "function", "filter", "begin", "process", "end", "class", "enum", "using",
            "namespace", "return", "break", "continue", "throw", "trap", "exit",
        ],
        controls: &[
            "if", "elseif", "else", "switch", "for", "foreach", "while", "do", "until", "try",
            "catch", "finally",
        ],
        literals: &["$true", "$false", "$null"],
        types: &[
            "Write-Host", "Write-Output", "Get-ChildItem", "Get-Content", "Set-Content",
            "Get-Item", "Test-Path", "New-Item", "Remove-Item", "Copy-Item", "Move-Item",
        ],
        dollar_vars: true,
        shell_commands: true,
        functions: false,
        case_insensitive: true,
        ..Spec::base()
    }
}

fn spec_batch() -> Spec {
    Spec {
        line_comments: &["REM ", "rem ", "::"],
        quotes: &['"'],
        keywords: &[
            "set", "setlocal", "endlocal", "echo", "call", "goto", "exit", "shift", "pushd",
            "popd", "cd", "dir", "copy", "move", "del", "ren", "mkdir", "rmdir", "type", "start",
        ],
        controls: &["if", "else", "for", "in", "do", "not", "exist", "defined", "errorlevel"],
        dollar_vars: false,
        shell_commands: false,
        case_insensitive: true,
        functions: false,
        ..Spec::base()
    }
}

fn spec_sql() -> Spec {
    Spec {
        line_comments: &["--"],
        block_comments: &[("/*", "*/")],
        quotes: &['\'', '"'],
        keywords: &[
            "select", "from", "where", "join", "inner", "left", "right", "full", "outer", "cross",
            "on", "as", "and", "or", "not", "in", "is", "like", "between", "exists", "group", "by",
            "order", "having", "limit", "offset", "insert", "into", "values", "update", "set",
            "delete", "create", "table", "view", "index", "trigger", "alter", "drop", "add",
            "column", "constraint", "primary", "key", "foreign", "references", "unique", "default",
            "check", "distinct", "union", "all", "top", "case", "when", "then", "else", "end",
            "asc", "desc", "with", "returning", "if", "replace", "temp", "temporary", "database",
            "schema", "begin", "commit", "rollback", "transaction", "explain", "analyze",
            "vacuum", "pragma",
        ],
        literals: &["null", "true", "false"],
        types: &[
            "int", "integer", "bigint", "smallint", "tinyint", "decimal", "numeric", "float",
            "real", "double", "boolean", "bool", "char", "varchar", "text", "date", "datetime",
            "timestamp", "time", "blob", "json", "jsonb", "uuid", "serial", "bigserial",
        ],
        case_insensitive: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_haskell() -> Spec {
    Spec {
        line_comments: &["--"],
        block_comments: &[("{-", "-}")],
        quotes: &['"', '\''],
        keywords: &[
            "module", "where", "import", "qualified", "as", "hiding", "data", "newtype", "type",
            "class", "instance", "deriving", "infix", "infixl", "infixr", "foreign", "default",
            "family", "forall", "stock", "anyclass", "via",
        ],
        controls: &["if", "then", "else", "case", "of", "let", "in", "do", "mdo", "proc"],
        literals: &["True", "False"],
        types: &[
            "Int", "Integer", "Float", "Double", "Char", "String", "Bool", "Maybe", "Either",
            "IO", "Just", "Nothing", "Left", "Right", "map", "filter", "foldr", "show", "read",
            "print", "putStrLn", "getLine", "return", "pure", "fmap",
        ],
        upper_type: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_elixir() -> Spec {
    Spec {
        line_comments: &["#"],
        quotes: &['"', '\''],
        keywords: &[
            "def", "defp", "defmodule", "defmacro", "defmacrop", "defstruct", "defprotocol",
            "defimpl", "defdelegate", "defguard", "defguardp", "defexception", "do", "end", "fn",
            "import", "alias", "require", "use", "with", "when", "in", "and", "or", "not",
            "module", "behaviour",
        ],
        controls: &["if", "else", "unless", "case", "cond", "for", "try", "rescue", "catch",
            "after", "raise", "throw", "receive", "send", "return"],
        literals: &["true", "false", "nil"],
        types: &[
            "String", "Integer", "Float", "List", "Map", "Tuple", "Atom", "Keyword", "Enum",
            "IO", "Kernel", "Process", "Task", "Agent", "GenServer", "Supervisor", "Stream",
        ],
        upper_type: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_erlang() -> Spec {
    Spec {
        line_comments: &["%"],
        quotes: &['"', '\''],
        keywords: &[
            "module", "export", "import", "record", "define", "include", "behaviour", "spec",
            "type", "opaque", "callback", "when", "of", "end", "after", "catch", "try", "receive",
        ],
        controls: &["case", "if", "fun", "begin"],
        literals: &["true", "false"],
        types: [
            "ok", "error", "undefined", "integer", "float", "atom", "list", "tuple", "map",
            "binary", "bitstring", "boolean", "number", "string", "pid", "reference", "term",
            "any", "none", "no_return",
        ]
        .as_slice(),
        upper_type: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_r() -> Spec {
    Spec {
        line_comments: &["#"],
        quotes: &['"', '\''],
        keywords: &["function", "if", "else", "for", "while", "repeat", "in", "next", "break"],
        literals: &["TRUE", "FALSE", "NULL", "NA", "NaN", "Inf"],
        types: &[
            "library", "require", "c", "list", "vector", "data.frame", "matrix", "factor",
            "ggplot", "aes", "print", "cat", "paste", "sapply", "lapply", "mean", "median",
            "sum", "length", "seq", "rep", "read.csv", "write.csv", "return",
        ],
        functions: true,
        upper_type: true,
        ..Spec::base()
    }
}

fn spec_julia() -> Spec {
    Spec {
        line_comments: &["#"],
        block_comments: &[("#=", "=#")],
        quotes: &['"'],
        triple_quotes: true,
        keywords: &[
            "function", "macro", "module", "baremodule", "struct", "mutable", "abstract", "type",
            "primitive", "const", "global", "local", "export", "import", "using", "include",
            "where", "do", "begin", "let", "quote", "end", "in", "isa", "as",
        ],
        controls: &[
            "if", "elseif", "else", "for", "while", "break", "continue", "return", "try",
            "catch", "finally", "throw",
        ],
        literals: &["true", "false", "nothing", "missing"],
        types: &[
            "Int", "Int8", "Int16", "Int32", "Int64", "UInt", "Float16", "Float32", "Float64",
            "Bool", "Char", "String", "Vector", "Matrix", "Array", "Dict", "Set", "Tuple",
            "NamedTuple", "Any", "Nothing", "Union", "DataType", "Function", "Symbol", "IO",
        ],
        upper_type: true,
        functions: true,
        ..Spec::base()
    }
}

fn spec_scala() -> Spec {
    let mut spec = spec_java();
    spec.keywords = &[
        "package", "import", "class", "trait", "object", "case", "sealed", "abstract", "final",
        "override", "implicit", "lazy", "val", "var", "def", "type", "extends", "with", "new",
        "this", "super", "private", "protected", "given", "using", "enum", "export", "open",
        "transparent", "inline", "opaque", "derives",
    ];
    spec.controls = &[
        "if", "then", "else", "match", "for", "yield", "while", "do", "try", "catch", "finally",
        "throw", "return",
    ];
    spec.literals = &["true", "false", "null", "None", "Some"];
    spec.types = &[
        "Int", "Long", "Short", "Byte", "Float", "Double", "Boolean", "Char", "Unit", "String",
        "Option", "Either", "List", "Vector", "Map", "Set", "Seq", "ArrayBuffer", "Future",
        "Try", "Success", "Failure", "Any", "Nothing", "AnyRef",
    ];
    spec
}

fn spec_dockerfile() -> Spec {
    Spec {
        line_comments: &["#"],
        quotes: &['"', '\''],
        keywords: &[
            "FROM", "RUN", "CMD", "LABEL", "EXPOSE", "ENV", "ADD", "COPY", "ENTRYPOINT", "VOLUME",
            "USER", "WORKDIR", "ARG", "ONBUILD", "STOPSIGNAL", "HEALTHCHECK", "SHELL", "AS",
        ],
        case_insensitive: true,
        functions: false,
        ..Spec::base()
    }
}

fn spec_make() -> Spec {
    Spec {
        line_comments: &["#"],
        quotes: &['"', '\''],
        keywords: &[
            "ifeq", "ifneq", "ifdef", "ifndef", "else", "endif", "include", "define", "endef",
            "override", "export", "unexport", "private", "vpath",
        ],
        controls: &[],
        functions: false,
        property_colon: true,
        ..Spec::base()
    }
}

fn spec_graphql() -> Spec {
    Spec {
        line_comments: &["#"],
        quotes: &['"'],
        triple_quotes: true,
        keywords: &[
            "query", "mutation", "subscription", "fragment", "on", "schema", "scalar", "type",
            "interface", "union", "enum", "input", "directive", "extend", "implements",
            "repeatable",
        ],
        literals: &["true", "false", "null"],
        types: &[
            "Int", "Float", "String", "Boolean", "ID", "Query", "Mutation", "Subscription",
        ],
        upper_type: true,
        functions: true,
        ..Spec::base()
    }
}

// ------------------------------------------------------------------- markup

fn scan_markup(code: &str) -> Vec<Vec<(String, TokenKind)>> {
    let chars: Vec<char> = code.chars().collect();
    let n = chars.len();
    let mut out = Lines::new();
    let mut i = 0usize;
    while i < n {
        let ch = chars[i];
        if ch == '\r' {
            i += 1;
            continue;
        }
        if ch == '\n' {
            out.push(TokenKind::Plain, "\n");
            i += 1;
            continue;
        }
        if starts_with(&chars, i, "<!--") {
            let s = i;
            i += 4;
            while i < n && !starts_with(&chars, i, "-->") {
                i += 1;
            }
            if i < n {
                i += 3;
            }
            out.push_chars(TokenKind::Comment, &chars[s..i]);
            continue;
        }
        if ch == '<' && i + 1 < n && (chars[i + 1].is_alphabetic() || matches!(chars[i + 1], '/' | '!' | '?')) {
            out.push_chars(TokenKind::Punctuation, &chars[i..i + 1]);
            i += 1;
            if i < n && chars[i] == '/' {
                out.push_chars(TokenKind::Punctuation, &chars[i..i + 1]);
                i += 1;
            }
            if i < n && matches!(chars[i], '!' | '?') {
                let s = i;
                while i < n && !chars[i].is_whitespace() && chars[i] != '>' {
                    i += 1;
                }
                out.push_chars(TokenKind::Keyword, &chars[s..i]);
            } else {
                let s = i;
                while i < n && (ident_continue(chars[i]) || matches!(chars[i], '-' | ':' | '.')) {
                    i += 1;
                }
                out.push_chars(TokenKind::Tag, &chars[s..i]);
            }
            while i < n && chars[i] != '>' {
                let c = chars[i];
                if c == '\n' {
                    out.push(TokenKind::Plain, "\n");
                    i += 1;
                } else if c == '"' || c == '\'' {
                    let end = scan_quoted(&chars, i, c, true);
                    out.push_chars(TokenKind::String, &chars[i..end]);
                    i = end;
                } else if c.is_whitespace() {
                    let s = i;
                    while i < n && chars[i].is_whitespace() && chars[i] != '\n' {
                        i += 1;
                    }
                    out.push_chars(TokenKind::Plain, &chars[s..i]);
                } else if ident_start(c) || c == '@' || c == ':' {
                    let s = i;
                    while i < n && (ident_continue(chars[i]) || matches!(chars[i], '-' | ':' | '.' | '@')) {
                        i += 1;
                    }
                    let word: String = chars[s..i].iter().collect();
                    let is_attr = chars.get(i).map_or(false, |c| *c == '=');
                    let kind = if is_attr {
                        TokenKind::Property
                    } else if word.chars().next().is_some_and(|c| c.is_alphabetic()) {
                        TokenKind::Property
                    } else {
                        TokenKind::Plain
                    };
                    out.push_chars(kind, &chars[s..i]);
                } else if c == '=' {
                    out.push_chars(TokenKind::Operator, &chars[i..i + 1]);
                    i += 1;
                } else if c == '/' && chars.get(i + 1) == Some(&'>') {
                    out.push_chars(TokenKind::Punctuation, &chars[i..i + 2]);
                    i += 2;
                } else {
                    out.push_chars(TokenKind::Punctuation, &chars[i..i + 1]);
                    i += 1;
                }
            }
            if i < n && chars[i] == '>' {
                out.push_chars(TokenKind::Punctuation, &chars[i..i + 1]);
                i += 1;
            }
            continue;
        }
        if ch == '&' {
            let s = i;
            i += 1;
            while i < n && (chars[i].is_alphanumeric() || chars[i] == '#') {
                i += 1;
            }
            if i < n && chars[i] == ';' {
                i += 1;
            }
            out.push_chars(TokenKind::Literal, &chars[s..i]);
            continue;
        }
        let s = i;
        while i < n && chars[i] != '<' && chars[i] != '&' && chars[i] != '\n' && chars[i] != '\r' {
            i += 1;
        }
        out.push_chars(TokenKind::Plain, &chars[s..i]);
    }
    out.rows
}

// ---------------------------------------------------------------------- css

fn scan_css(code: &str, preprocessor: bool) -> Vec<Vec<(String, TokenKind)>> {
    let chars: Vec<char> = code.chars().collect();
    let n = chars.len();
    let mut out = Lines::new();
    let mut i = 0usize;
    while i < n {
        let ch = chars[i];
        if ch == '\r' {
            i += 1;
            continue;
        }
        if ch == '\n' {
            out.push(TokenKind::Plain, "\n");
            i += 1;
            continue;
        }
        if starts_with(&chars, i, "/*") {
            let s = i;
            i += 2;
            while i < n && !starts_with(&chars, i, "*/") {
                i += 1;
            }
            if i < n {
                i += 2;
            }
            out.push_chars(TokenKind::Comment, &chars[s..i]);
            continue;
        }
        if preprocessor && ch == '/' && chars.get(i + 1) == Some(&'/') {
            let s = i;
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            out.push_chars(TokenKind::Comment, &chars[s..i]);
            continue;
        }
        if ch.is_whitespace() {
            let s = i;
            while i < n && chars[i].is_whitespace() && chars[i] != '\n' {
                i += 1;
            }
            out.push_chars(TokenKind::Plain, &chars[s..i]);
            continue;
        }
        if ch == '"' || ch == '\'' {
            let end = scan_quoted(&chars, i, ch, false);
            out.push_chars(TokenKind::String, &chars[i..end]);
            i = end;
            continue;
        }
        if ch == '@' {
            let s = i;
            i += 1;
            while i < n && (ident_continue(chars[i]) || chars[i] == '-') {
                i += 1;
            }
            out.push_chars(TokenKind::Keyword, &chars[s..i]);
            continue;
        }
        if ch == '#' {
            let s = i;
            let mut j = i + 1;
            while j < n && chars[j].is_ascii_hexdigit() {
                j += 1;
            }
            let len = j - i - 1;
            if matches!(len, 3 | 4 | 6 | 8) && chars.get(j).map_or(true, |c| !ident_continue(*c)) {
                out.push_chars(TokenKind::Number, &chars[s..j]);
                i = j;
            } else {
                while j < n && (ident_continue(chars[j]) || chars[j] == '-') {
                    j += 1;
                }
                out.push_chars(TokenKind::Tag, &chars[s..j]);
                i = j;
            }
            continue;
        }
        if ch == '.' && i + 1 < n && (ident_start(chars[i + 1]) || chars[i + 1] == '-') {
            let s = i;
            i += 1;
            while i < n && (ident_continue(chars[i]) || chars[i] == '-') {
                i += 1;
            }
            out.push_chars(TokenKind::Tag, &chars[s..i]);
            continue;
        }
        if ch.is_ascii_digit() || (ch == '-' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit())) {
            let s = i;
            if ch == '-' {
                i += 1;
            }
            while i < n && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            while i < n && (chars[i].is_alphabetic() || chars[i] == '%') {
                i += 1;
            }
            out.push_chars(TokenKind::Number, &chars[s..i]);
            continue;
        }
        if ident_start(ch) || ch == '-' || ch == '$' {
            let s = i;
            if ch == '$' {
                i += 1;
            }
            while i < n && (ident_continue(chars[i]) || chars[i] == '-') {
                i += 1;
            }
            let word: String = chars[s..i].iter().collect();
            let mut j = i;
            while j < n && chars[j] == ' ' {
                j += 1;
            }
            let kind = if word == "important" {
                TokenKind::Keyword
            } else if j < n && chars[j] == ':' {
                TokenKind::Property
            } else if j < n && chars[j] == '(' {
                TokenKind::Function
            } else {
                TokenKind::Plain
            };
            out.push_chars(kind, &chars[s..i]);
            continue;
        }
        let kind = if "{}():;,>+~*=~|!".contains(ch) {
            TokenKind::Punctuation
        } else {
            TokenKind::Operator
        };
        out.push_chars(kind, &chars[i..i + 1]);
        i += 1;
    }
    out.rows
}

// --------------------------------------------------------------------- json

fn scan_json(code: &str, allow_comments: bool) -> Vec<Vec<(String, TokenKind)>> {
    let chars: Vec<char> = code.chars().collect();
    let n = chars.len();
    let mut out = Lines::new();
    let mut i = 0usize;
    while i < n {
        let ch = chars[i];
        if ch == '\r' {
            i += 1;
            continue;
        }
        if ch == '\n' {
            out.push(TokenKind::Plain, "\n");
            i += 1;
            continue;
        }
        if allow_comments && starts_with(&chars, i, "//") {
            let s = i;
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            out.push_chars(TokenKind::Comment, &chars[s..i]);
            continue;
        }
        if allow_comments && starts_with(&chars, i, "/*") {
            let s = i;
            i += 2;
            while i < n && !starts_with(&chars, i, "*/") {
                i += 1;
            }
            if i < n {
                i += 2;
            }
            out.push_chars(TokenKind::Comment, &chars[s..i]);
            continue;
        }
        if ch == '"' {
            let end = scan_quoted(&chars, i, '"', false);
            let mut j = end;
            while j < n && chars[j].is_whitespace() {
                j += 1;
            }
            let kind = if j < n && chars[j] == ':' {
                TokenKind::Property
            } else {
                TokenKind::String
            };
            out.push_chars(kind, &chars[i..end]);
            i = end;
            continue;
        }
        if ch.is_ascii_digit() || (ch == '-' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit())) {
            let s = i;
            i += 1;
            while i < n && (chars[i].is_ascii_digit() || matches!(chars[i], '.' | 'e' | 'E' | '+' | '-')) {
                i += 1;
            }
            out.push_chars(TokenKind::Number, &chars[s..i]);
            continue;
        }
        if ident_start(ch) {
            let s = i;
            while i < n && ident_continue(chars[i]) {
                i += 1;
            }
            let word: String = chars[s..i].iter().collect();
            let kind = if matches!(word.as_str(), "true" | "false" | "null") {
                TokenKind::Literal
            } else {
                TokenKind::Property
            };
            out.push_chars(kind, &chars[s..i]);
            continue;
        }
        if ch.is_whitespace() {
            let s = i;
            while i < n && chars[i].is_whitespace() && chars[i] != '\n' {
                i += 1;
            }
            out.push_chars(TokenKind::Plain, &chars[s..i]);
            continue;
        }
        let kind = if "{}[],:".contains(ch) {
            TokenKind::Punctuation
        } else {
            TokenKind::Operator
        };
        out.push_chars(kind, &chars[i..i + 1]);
        i += 1;
    }
    out.rows
}

// ----------------------------------------------------------- yaml / toml / ini

fn scan_config(code: &str, lang: &str) -> Vec<Vec<(String, TokenKind)>> {
    let chars: Vec<char> = code.chars().collect();
    let n = chars.len();
    let mut out = Lines::new();
    let mut i = 0usize;
    let ini_style = matches!(lang, "ini" | "cfg" | "conf" | "properties" | "env" | "dotenv");
    let comment_chars: &[char] = if ini_style && !matches!(lang, "env" | "dotenv") {
        &[';', '#']
    } else {
        &['#']
    };
    let key_position = |chars: &[char], i: usize| -> bool {
        let mut idx = i;
        while idx > 0 {
            idx -= 1;
            let c = chars[idx];
            if c == '\n' {
                return true;
            }
            if c == ' ' || c == '\t' || c == '-' {
                continue;
            }
            return false;
        }
        true
    };
    while i < n {
        let ch = chars[i];
        if ch == '\r' {
            i += 1;
            continue;
        }
        if ch == '\n' {
            out.push(TokenKind::Plain, "\n");
            i += 1;
            continue;
        }
        if comment_chars.contains(&ch) && (ch == ';' || at_line_start(&chars, i) || chars[i - 1].is_whitespace()) {
            if lang == "toml" || lang == "yaml" || lang == "yml" || ini_style {
                if at_line_start(&chars, i) {
                    let s = i;
                    while i < n && chars[i] != '\n' {
                        i += 1;
                    }
                    out.push_chars(TokenKind::Comment, &chars[s..i]);
                    continue;
                }
            }
        }
        if ch == '"' || ch == '\'' {
            let end = scan_quoted(&chars, i, ch, false);
            let mut j = end;
            while j < n && chars[j] == ' ' {
                j += 1;
            }
            let kind = if j < n && matches!(chars[j], ':' | '=') {
                TokenKind::Property
            } else {
                TokenKind::String
            };
            out.push_chars(kind, &chars[i..end]);
            i = end;
            continue;
        }
        if ch == '[' && at_line_start(&chars, i) {
            let s = i;
            while i < n && chars[i] != ']' && chars[i] != '\n' {
                i += 1;
            }
            if i < n && chars[i] == ']' {
                i += 1;
            }
            out.push_chars(TokenKind::Tag, &chars[s..i]);
            continue;
        }
        if ident_start(ch) || (key_position(&chars, i) && matches!(ch, '$' | '.')) || ch == '-' && key_position(&chars, i) && chars.get(i + 1).is_some_and(|c| c.is_whitespace()) {
            let s = i;
            while i < n && (ident_continue(chars[i]) || matches!(chars[i], '-' | '.' | '/' | '$')) {
                i += 1;
            }
            if i == s {
                out.push_chars(TokenKind::Punctuation, &chars[i..i + 1]);
                i += 1;
                continue;
            }
            let word: String = chars[s..i].iter().collect();
            let mut j = i;
            while j < n && chars[j] == ' ' {
                j += 1;
            }
            let lower = word.to_ascii_lowercase();
            let kind = if matches!(lower.as_str(), "true" | "false" | "null" | "yes" | "no" | "on" | "off" | "~") {
                TokenKind::Literal
            } else if j < n && matches!(chars[j], ':' | '=') && key_position(&chars, s) {
                TokenKind::Property
            } else if key_position(&chars, i) && chars.get(i).map_or(false, |c| c.is_whitespace()) {
                // bare scalar value at line start after `- `
                TokenKind::Plain
            } else {
                TokenKind::Plain
            };
            out.push_chars(kind, &chars[s..i]);
            continue;
        }
        if ch.is_ascii_digit() || (ch == '-' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit())) {
            let s = i;
            i += 1;
            while i < n && (chars[i].is_ascii_alphanumeric() || matches!(chars[i], '.' | ':' | '-' | '_' | '+')) {
                i += 1;
            }
            out.push_chars(TokenKind::Number, &chars[s..i]);
            continue;
        }
        if ch.is_whitespace() {
            let s = i;
            while i < n && chars[i].is_whitespace() && chars[i] != '\n' {
                i += 1;
            }
            out.push_chars(TokenKind::Plain, &chars[s..i]);
            continue;
        }
        let kind = if "#{},:[]".contains(ch) && ch != '#' {
            TokenKind::Punctuation
        } else if ch == '-' {
            TokenKind::Punctuation
        } else {
            TokenKind::Plain
        };
        out.push_chars(kind, &chars[i..i + 1]);
        i += 1;
    }
    out.rows
}

// -------------------------------------------------------------------- diff

fn scan_diff(code: &str) -> Vec<Vec<(String, TokenKind)>> {
    let mut out = Lines::new();
    let mut first = true;
    for line in code.split('\n') {
        if !first {
            out.push(TokenKind::Plain, "\n");
        }
        first = false;
        let kind = if line.starts_with("+++") || line.starts_with("---") {
            TokenKind::Keyword
        } else if line.starts_with('+') {
            TokenKind::String
        } else if line.starts_with('-') {
            TokenKind::Number
        } else if line.starts_with("@@") {
            TokenKind::Macro
        } else if line.starts_with("diff ") || line.starts_with("index ") {
            TokenKind::Comment
        } else {
            TokenKind::Plain
        };
        out.push(kind, line);
    }
    out.rows
}

// ----------------------------------------------------------------- markdown

fn scan_markdown(code: &str) -> Vec<Vec<(String, TokenKind)>> {
    let mut out = Lines::new();
    let mut first = true;
    let mut in_fence = false;
    for line in code.split('\n') {
        if !first {
            out.push(TokenKind::Plain, "\n");
        }
        first = false;
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            out.push(TokenKind::Macro, line);
            continue;
        }
        if in_fence {
            out.push(TokenKind::Plain, line);
            continue;
        }
        if line.trim_start().starts_with('#') {
            out.push(TokenKind::Keyword, line);
        } else if line.trim_start().starts_with('>') {
            out.push(TokenKind::Comment, line);
        } else if line.trim_start().starts_with("- ") || line.trim_start().starts_with("* ") {
            out.push(TokenKind::Punctuation, &line[..line.len() - line.trim_start().len() + 1]);
            out.push(TokenKind::Plain, &line[line.len() - line.trim_start().len() + 1..]);
        } else {
            out.push(TokenKind::Plain, line);
        }
    }
    out.rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(lang: &str, code: &str) -> Vec<TokenKind> {
        highlight(code, lang)
            .into_iter()
            .flatten()
            .map(|(_, kind)| kind)
            .collect()
    }

    #[test]
    fn highlights_rust_keywords_and_macros() {
        let kinds = kinds("rust", "fn main() { println!(\"hi\"); }");
        assert!(kinds.contains(&TokenKind::Keyword));
        assert!(kinds.contains(&TokenKind::Function));
        assert!(kinds.contains(&TokenKind::Macro));
        assert!(kinds.contains(&TokenKind::String));
    }

    #[test]
    fn unknown_language_is_plain() {
        assert!(highlight("let x = 1;", "brainfuck").is_empty());
    }

    #[test]
    fn rows_match_source_lines() {
        let rows = highlight("fn a() {\n    // hi\n}\n", "rust");
        assert_eq!(rows.len(), 4);
        assert!(rows[1].iter().any(|(_, k)| *k == TokenKind::Comment));
    }
}
