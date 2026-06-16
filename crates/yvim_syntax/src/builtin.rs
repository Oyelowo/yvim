use crate::definition::SyntaxDefinition;
use crate::pattern::SyntaxPattern;
use yvim_colors::HighlightGroup;

/// Rust syntax definition.
pub fn rust() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("rust");
    def.add_extension("rs");

    add_c_style_comments(&mut def);
    add_rust_block_comment_region(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_chars(&mut def);
    add_rust_raw_strings(&mut def);
    add_rust_keywords(&mut def);
    add_rust_types(&mut def);
    add_numbers(&mut def);
    add_rust_functions(&mut def);
    add_rust_lifetimes(&mut def);
    add_rust_attributes(&mut def);

    def
}

/// C syntax definition.
pub fn c() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("c");
    def.add_extension("c");
    def.add_extension("h");

    add_c_style_comments(&mut def);
    add_c_block_comment_region(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_chars(&mut def);
    add_c_keywords(&mut def);
    add_c_types(&mut def);
    add_numbers(&mut def);
    add_c_preproc(&mut def);

    def
}

/// C++ syntax definition.
pub fn cpp() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("cpp");
    def.add_extension("cpp");
    def.add_extension("cc");
    def.add_extension("cxx");
    def.add_extension("hpp");
    def.add_extension("hxx");

    add_c_style_comments(&mut def);
    add_c_block_comment_region(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_chars(&mut def);
    add_cpp_keywords(&mut def);
    add_cpp_types(&mut def);
    add_numbers(&mut def);
    add_c_preproc(&mut def);

    def
}

/// Go syntax definition.
pub fn go() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("go");
    def.add_extension("go");

    add_c_style_comments(&mut def);
    add_c_block_comment_region(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_chars(&mut def);
    add_go_keywords(&mut def);
    add_go_types(&mut def);
    add_numbers(&mut def);
    add_go_functions(&mut def);

    def
}

/// Java syntax definition.
pub fn java() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("java");
    def.add_extension("java");

    add_c_style_comments(&mut def);
    add_c_block_comment_region(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_chars(&mut def);
    add_java_keywords(&mut def);
    add_java_types(&mut def);
    add_numbers(&mut def);
    add_java_functions(&mut def);
    add_java_annotations(&mut def);

    def
}

/// TypeScript syntax definition.
pub fn typescript() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("typescript");
    def.add_extension("ts");
    def.add_extension("tsx");

    add_c_style_comments(&mut def);
    add_c_block_comment_region(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_chars(&mut def);
    add_js_template_literals(&mut def);
    add_ts_keywords(&mut def);
    add_ts_types(&mut def);
    add_numbers(&mut def);
    add_ts_functions(&mut def);

    def
}

/// JSON syntax definition.
pub fn json() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("json");
    def.add_extension("json");

    add_double_quoted_strings(&mut def);
    add_numbers(&mut def);
    add_json_keywords(&mut def);

    def
}

/// HTML syntax definition.
pub fn html() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("html");
    def.add_extension("html");
    def.add_extension("htm");

    add_html_comments(&mut def);
    add_html_doctype(&mut def);
    add_html_tags(&mut def);
    add_html_attributes(&mut def);
    add_html_strings(&mut def);
    add_html_entities(&mut def);

    def
}

/// CSS syntax definition.
pub fn css() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("css");
    def.add_extension("css");

    add_c_block_comment_region(&mut def);
    add_css_selectors(&mut def);
    add_css_properties(&mut def);
    add_css_values(&mut def);
    add_css_numbers(&mut def);
    add_css_strings(&mut def);

    def
}

/// SQL syntax definition.
pub fn sql() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("sql");
    def.add_extension("sql");

    add_sql_line_comments(&mut def);
    add_c_block_comment_region(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_strings(&mut def);
    add_sql_keywords(&mut def);
    add_sql_functions(&mut def);
    add_numbers(&mut def);

    def
}

/// Bash syntax definition.
pub fn bash() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("bash");
    def.add_extension("sh");
    def.add_extension("bash");

    add_hash_comments(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_strings(&mut def);
    add_bash_keywords(&mut def);
    add_bash_builtins(&mut def);
    add_numbers(&mut def);

    def
}

/// Lua syntax definition.
pub fn lua() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("lua");
    def.add_extension("lua");

    add_lua_line_comments(&mut def);
    add_lua_block_comment_region(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_strings(&mut def);
    add_lua_multi_line_strings(&mut def);
    add_lua_keywords(&mut def);
    add_lua_functions(&mut def);
    add_numbers(&mut def);

    def
}

/// Python syntax definition.
pub fn python() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("python");
    def.add_extension("py");

    add_hash_comments(&mut def);
    add_python_triple_quoted_region(&mut def);
    add_triple_quoted_strings(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_chars(&mut def);
    add_python_keywords(&mut def);
    add_python_types(&mut def);
    add_numbers(&mut def);
    add_python_functions(&mut def);

    def
}

/// JavaScript syntax definition.
pub fn javascript() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("javascript");
    def.add_extension("js");
    def.add_extension("jsx");

    add_c_style_comments(&mut def);
    add_c_block_comment_region(&mut def);
    add_double_quoted_strings(&mut def);
    add_single_quoted_chars(&mut def);
    add_js_template_literals(&mut def);
    add_js_keywords(&mut def);
    add_numbers(&mut def);
    add_js_functions(&mut def);

    def
}

/// Markdown syntax definition.
pub fn markdown() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("markdown");
    def.add_extension("md");
    def.add_extension("markdown");

    add_markdown_headers(&mut def);
    add_markdown_inline(&mut def);
    add_markdown_code(&mut def);
    add_markdown_links(&mut def);

    def
}

/// TOML syntax definition.
pub fn toml() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("toml");
    def.add_extension("toml");

    add_hash_comments(&mut def);
    add_toml_sections(&mut def);
    add_toml_keys(&mut def);
    add_double_quoted_strings(&mut def);
    add_toml_literal_strings(&mut def);
    add_numbers(&mut def);
    add_toml_booleans(&mut def);

    def
}

/// YAML syntax definition.
pub fn yaml() -> SyntaxDefinition {
    let mut def = SyntaxDefinition::new("yaml");
    def.add_extension("yaml");
    def.add_extension("yml");

    add_hash_comments(&mut def);
    add_yaml_strings(&mut def);
    add_numbers(&mut def);
    add_yaml_booleans(&mut def);
    add_yaml_keys(&mut def);
    add_yaml_lists(&mut def);

    def
}

fn add_c_style_comments(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"//.*", HighlightGroup::Comment, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"/\*", HighlightGroup::Comment, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"///.*", HighlightGroup::SpecialComment, 2).unwrap());
    def.add_pattern(SyntaxPattern::new(r"//!.*", HighlightGroup::SpecialComment, 2).unwrap());
}

fn add_c_block_comment_region(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new_region(r"/\*", r"\*/", HighlightGroup::Comment, 10).unwrap(),
    );
}

fn add_rust_block_comment_region(def: &mut SyntaxDefinition) {
    // Rust doc block comments get higher priority than normal block comments.
    def.add_pattern(
        SyntaxPattern::new_region(r"/\*\*", r"\*/", HighlightGroup::SpecialComment, 11).unwrap(),
    );
    def.add_pattern(
        SyntaxPattern::new_region(r"/\*!", r"\*/", HighlightGroup::SpecialComment, 11).unwrap(),
    );
    def.add_pattern(
        SyntaxPattern::new_region(r"/\*", r"\*/", HighlightGroup::Comment, 10).unwrap(),
    );
}

fn add_python_triple_quoted_region(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new_region(r#"""""#, r#"""""#, HighlightGroup::String, 10).unwrap(),
    );
    def.add_pattern(SyntaxPattern::new_region(r"'''", r"'''", HighlightGroup::String, 10).unwrap());
}

fn add_lua_block_comment_region(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new_region(r"--\[\[", r"\]\]", HighlightGroup::Comment, 10).unwrap(),
    );
}

fn add_lua_multi_line_strings(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new_region(r"\[\[", r"\]\]", HighlightGroup::String, 10).unwrap(),
    );
    def.add_pattern(
        SyntaxPattern::new_region(r"\[=*\[", r"\]=*\]", HighlightGroup::String, 10).unwrap(),
    );
}

fn add_js_template_literals(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new_region(r"`", r"`", HighlightGroup::String, 10).unwrap());
}

fn add_hash_comments(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"#.*", HighlightGroup::Comment, 1).unwrap());
}

fn add_double_quoted_strings(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r#""(?:\\.|[^"\\])*""#, HighlightGroup::String, 1).unwrap());
}

fn add_single_quoted_chars(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"'(?:\\.|[^'\\])'", HighlightGroup::Character, 1).unwrap());
}

fn add_single_quoted_strings(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"'(?:\\.|[^'\\])*'", HighlightGroup::String, 1).unwrap());
}

fn add_triple_quoted_strings(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r#""""(?:\\.|[^"\\])*?""""#, HighlightGroup::String, 1).unwrap(),
    );
    def.add_pattern(
        SyntaxPattern::new(r"'''(?:\\.|[^'\\])*?'''", HighlightGroup::String, 1).unwrap(),
    );
}

fn add_rust_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:fn|let|mut|const|static|if|else|match|while|for|loop|return|break|continue|use|mod|pub|crate|self|Self|super|impl|trait|struct|enum|type|where|async|await|move|unsafe|ref|dyn|as|in|box|yield|try)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_rust_types(def: &mut SyntaxDefinition) {
    let types = r"\b(?:i8|i16|i32|i64|i128|isize|u8|u16|u32|u64|u128|usize|f32|f64|bool|char|str|String|Vec|Option|Result|Box|Rc|Arc|HashMap|VecDeque|HashSet|BTreeMap|LinkedList)\b";
    def.add_pattern(SyntaxPattern::new(types, HighlightGroup::Type, 1).unwrap());
}

fn add_numbers(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"\b\d+(\.\d+)?\b", HighlightGroup::Number, 1).unwrap());
}

fn add_rust_functions(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\bfn\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
}

fn add_rust_raw_strings(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r##"r#*"(?:[^"]|\\")*"#*"##, HighlightGroup::String, 1).unwrap(),
    );
}

fn add_rust_lifetimes(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"'[a-zA-Z_][a-zA-Z0-9_]*", HighlightGroup::Special, 1).unwrap(),
    );
}

fn add_rust_attributes(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"#\!?\[[^\]]+\]", HighlightGroup::PreProc, 1).unwrap());
}

fn add_c_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:auto|break|case|const|continue|default|do|else|enum|extern|for|goto|if|inline|register|restrict|return|sizeof|static|struct|switch|typedef|union|volatile|while)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_c_types(def: &mut SyntaxDefinition) {
    let types = r"\b(?:char|short|int|long|float|double|void|signed|unsigned|bool|size_t|ssize_t|ptrdiff_t|intptr_t|uintptr_t)\b";
    def.add_pattern(SyntaxPattern::new(types, HighlightGroup::Type, 1).unwrap());
}

fn add_c_preproc(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"^\s*#\s*(?:include|define|undef|ifdef|ifndef|if|else|elif|endif|error|pragma|warning)\b.*", HighlightGroup::PreProc, 1).unwrap(),
    );
}

fn add_cpp_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:alignas|alignof|and|and_eq|asm|auto|bitand|bitor|bool|break|case|catch|class|compl|concept|const|consteval|constexpr|constinit|continue|co_await|co_return|co_yield|decltype|default|delete|do|dynamic_cast|else|enum|explicit|export|extern|false|for|friend|goto|if|inline|mutable|namespace|new|noexcept|not|not_eq|nullptr|operator|or|or_eq|private|protected|public|register|reinterpret_cast|requires|return|sizeof|static|static_assert|static_cast|struct|switch|template|this|thread_local|throw|true|try|typedef|typeid|typename|union|using|virtual|volatile|while|xor|xor_eq)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_cpp_types(def: &mut SyntaxDefinition) {
    let types = r"\b(?:char|wchar_t|char8_t|char16_t|char32_t|short|int|long|float|double|void|signed|unsigned|bool|size_t|ssize_t|ptrdiff_t|intptr_t|uintptr_t|string|vector|map|set|array|tuple|optional|variant|unique_ptr|shared_ptr)\b";
    def.add_pattern(SyntaxPattern::new(types, HighlightGroup::Type, 1).unwrap());
}

fn add_go_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:break|case|chan|const|continue|default|defer|else|fallthrough|for|func|go|goto|if|import|interface|map|package|range|return|select|struct|switch|type|var)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_go_types(def: &mut SyntaxDefinition) {
    let types = r"\b(?:bool|byte|complex64|complex128|error|float32|float64|int|int8|int16|int32|int64|rune|string|uint|uint8|uint16|uint32|uint64|uintptr)\b";
    def.add_pattern(SyntaxPattern::new(types, HighlightGroup::Type, 1).unwrap());
}

fn add_go_functions(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\bfunc\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
    def.add_pattern(
        SyntaxPattern::new(
            r"\bfunc\s+\([^)]*\)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
}

fn add_java_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:abstract|assert|break|case|catch|class|const|continue|default|do|else|enum|extends|final|finally|for|goto|if|implements|import|instanceof|interface|native|new|package|private|protected|public|return|static|strictfp|super|switch|synchronized|this|throw|throws|transient|try|volatile|while)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_java_types(def: &mut SyntaxDefinition) {
    let types = r"\b(?:boolean|byte|char|double|float|int|long|short|void|String|Integer|Double|Boolean|Object|Class|List|Map|Set)\b";
    def.add_pattern(SyntaxPattern::new(types, HighlightGroup::Type, 1).unwrap());
}

fn add_java_functions(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\b(?:void|int|char|boolean|float|double|long|short|byte|String)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
}

fn add_java_annotations(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"@[A-Za-z_][A-Za-z0-9_]*", HighlightGroup::PreProc, 1).unwrap(),
    );
}

fn add_ts_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:break|case|catch|class|const|continue|debugger|default|delete|do|else|enum|export|extends|false|finally|for|function|if|import|in|instanceof|interface|let|new|null|return|super|switch|this|throw|true|try|typeof|var|void|while|with|yield|await|async|implements|private|protected|public|readonly|static|type|namespace|declare|abstract|as|satisfies|from|of|keyof|infer|never|unknown|any|undefined)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_ts_types(def: &mut SyntaxDefinition) {
    let types = r"\b(?:string|number|boolean|symbol|bigint|undefined|null|object|any|unknown|never|void|Array|Record|Partial|Required|Readonly|Pick|Omit|Exclude|Extract|ReturnType|Parameters|Promise|Map|Set)\b";
    def.add_pattern(SyntaxPattern::new(types, HighlightGroup::Type, 1).unwrap());
}

fn add_ts_functions(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\bfunction\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
    def.add_pattern(
        SyntaxPattern::new(
            r"\b(?:const|let|var)\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*=\s*(?:function|\([^)]*\)\s*=>)",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
}

fn add_json_keywords(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"\b(?:true|false|null)\b", HighlightGroup::Boolean, 1).unwrap(),
    );
}

fn add_html_comments(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new_region(r"<!--", r"-->", HighlightGroup::Comment, 10).unwrap(),
    );
}

fn add_html_doctype(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"<!DOCTYPE[^>]*>", HighlightGroup::PreProc, 1).unwrap());
}

fn add_html_tags(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"</?[a-zA-Z][a-zA-Z0-9\-]*", HighlightGroup::Tag, 1).unwrap(),
    );
}

fn add_html_attributes(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\s([a-zA-Z_][a-zA-Z0-9_\-]*)=",
            HighlightGroup::Identifier,
            1,
        )
        .unwrap(),
    );
}

fn add_html_strings(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r#""(?:\\.|[^"\\])*""#, HighlightGroup::String, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"'(?:\\.|[^'\\])*'", HighlightGroup::String, 1).unwrap());
}

fn add_html_entities(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"&(?:#[0-9]+|#x[0-9a-fA-F]+|[a-zA-Z][a-zA-Z0-9]*);",
            HighlightGroup::Special,
            1,
        )
        .unwrap(),
    );
}

fn add_css_selectors(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"[.#][a-zA-Z_][a-zA-Z0-9_\-]*",
            HighlightGroup::Identifier,
            1,
        )
        .unwrap(),
    );
    def.add_pattern(
        SyntaxPattern::new(
            r"\b(?:html|body|div|span|p|a|h[1-6]|ul|ol|li|header|footer|nav|section|article|aside|main|form|input|button|label|select|option|table|tr|td|th|thead|tbody|tfoot|img|video|audio|canvas|svg|iframe|script|style|link|meta|title)\b",
            HighlightGroup::Tag,
            1,
        )
        .unwrap(),
    );
}

fn add_css_properties(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"\b(?:color|background|border|margin|padding|width|height|display|position|font|text|align|content|overflow|float|clear|cursor|opacity|transform|transition|animation|box|flex|grid)\s*:", HighlightGroup::Type, 1).unwrap(),
    );
}

fn add_css_values(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"\b(?:absolute|relative|fixed|static|sticky|block|inline|none|flex|grid|inherit|initial|unset|center|left|right|top|bottom|solid|dashed|dotted|hidden|visible|auto|important)\b", HighlightGroup::Keyword, 1).unwrap(),
    );
}

fn add_css_numbers(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\b\d+(?:\.\d+)?(?:px|em|rem|%|vh|vw|pt|pc|ex|ch|cm|mm|in|deg|rad|turn|s|ms)?\b",
            HighlightGroup::Number,
            1,
        )
        .unwrap(),
    );
}

fn add_css_strings(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r#""(?:\\.|[^"\\])*""#, HighlightGroup::String, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"'(?:\\.|[^'\\])*'", HighlightGroup::String, 1).unwrap());
}

fn add_sql_line_comments(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"--.*", HighlightGroup::Comment, 1).unwrap());
}

fn add_sql_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:SELECT|INSERT|UPDATE|DELETE|FROM|WHERE|JOIN|LEFT|RIGHT|INNER|OUTER|ON|GROUP|ORDER|BY|HAVING|LIMIT|OFFSET|UNION|ALL|DISTINCT|CREATE|TABLE|INDEX|VIEW|DROP|ALTER|ADD|COLUMN|VALUES|INTO|SET|AND|OR|NOT|NULL|IS|IN|BETWEEN|LIKE|EXISTS|CASE|WHEN|THEN|ELSE|END|AS|ASC|DESC|PRIMARY|KEY|FOREIGN|REFERENCES|CONSTRAINT|DEFAULT|UNIQUE|CHECK|AUTO_INCREMENT|IF|FOREIGN)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_sql_functions(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"\b(?:COUNT|SUM|AVG|MIN|MAX|COALESCE|NULLIF|CAST|CONCAT|SUBSTRING|TRIM|UPPER|LOWER|LENGTH|ROUND|DATE|NOW|CURRENT_TIMESTAMP)\s*\(", HighlightGroup::Function, 1).unwrap(),
    );
}

fn add_bash_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:if|then|else|elif|fi|case|esac|for|while|do|done|in|function|return|break|continue|shift|export|local|readonly|unset|declare|typeset)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_bash_builtins(def: &mut SyntaxDefinition) {
    let builtins = r"\b(?:echo|printf|read|cd|pwd|ls|cat|grep|sed|awk|test|\[|\]|true|false|exit|source|\.\s|exec|wait|kill|trap)\b";
    def.add_pattern(SyntaxPattern::new(builtins, HighlightGroup::Function, 1).unwrap());
}

fn add_lua_line_comments(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"--.*", HighlightGroup::Comment, 1).unwrap());
}

fn add_lua_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:and|break|do|else|elseif|end|false|for|function|goto|if|in|local|nil|not|or|repeat|return|then|true|until|while)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_lua_functions(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\bfunction\s+([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
    def.add_pattern(
        SyntaxPattern::new(
            r"\b([a-zA-Z_][a-zA-Z0-9_]*)\s*\(",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
}

fn add_python_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:def|class|if|elif|else|for|while|try|except|finally|with|as|import|from|return|yield|lambda|pass|break|continue|raise|assert|del|global|nonlocal|and|or|not|in|is|None|True|False)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_python_types(def: &mut SyntaxDefinition) {
    let types = r"\b(?:int|float|str|list|dict|tuple|set|frozenset|bool|bytes|bytearray|memoryview|object|type|complex)\b";
    def.add_pattern(SyntaxPattern::new(types, HighlightGroup::Type, 1).unwrap());
}

fn add_python_functions(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\bdef\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
}

fn add_js_keywords(def: &mut SyntaxDefinition) {
    let kw = r"\b(?:function|const|let|var|if|else|for|while|do|switch|case|break|continue|return|try|catch|finally|throw|new|this|typeof|instanceof|void|delete|in|of|with|yield|await|async|class|extends|super|import|export|default|from|as|static|get|set)\b";
    def.add_pattern(SyntaxPattern::new(kw, HighlightGroup::Keyword, 1).unwrap());
}

fn add_js_functions(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\bfunction\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            HighlightGroup::Function,
            1,
        )
        .unwrap(),
    );
}

fn add_markdown_headers(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"^#{1,6}\s+.*$", HighlightGroup::Title, 1).unwrap());
}

fn add_markdown_inline(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"\*\*[^*]+\*\*", HighlightGroup::Bold, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"__[^_]+__", HighlightGroup::Bold, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"\*[^*]+\*", HighlightGroup::Italic, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"_[^_]+_", HighlightGroup::Italic, 1).unwrap());
}

fn add_markdown_code(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"`[^`]+`", HighlightGroup::Special, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"```[\s\S]*?```", HighlightGroup::Special, 1).unwrap());
}

fn add_markdown_links(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"\[([^\]]+)\]\([^)]+\)", HighlightGroup::Underlined, 1).unwrap(),
    );
}

fn add_toml_sections(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"^\[[^\]]+\]", HighlightGroup::Type, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"^\[\[[^\]]+\]\]", HighlightGroup::Type, 1).unwrap());
}

fn add_toml_keys(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(r"[a-zA-Z_][a-zA-Z0-9_]*\s*=", HighlightGroup::Identifier, 1).unwrap(),
    );
}

fn add_toml_booleans(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"\b(?:true|false)\b", HighlightGroup::Boolean, 1).unwrap());
}

fn add_toml_literal_strings(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"'[^']*'", HighlightGroup::String, 1).unwrap());
}

fn add_yaml_strings(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r#""(?:\\.|[^"\\])*""#, HighlightGroup::String, 1).unwrap());
    def.add_pattern(SyntaxPattern::new(r"'[^']*'", HighlightGroup::String, 1).unwrap());
}

fn add_yaml_booleans(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"\b(?:true|false|null|yes|no)\b",
            HighlightGroup::Boolean,
            1,
        )
        .unwrap(),
    );
}

fn add_yaml_keys(def: &mut SyntaxDefinition) {
    def.add_pattern(
        SyntaxPattern::new(
            r"^[a-zA-Z_][a-zA-Z0-9_]*\s*:",
            HighlightGroup::Identifier,
            1,
        )
        .unwrap(),
    );
}

fn add_yaml_lists(def: &mut SyntaxDefinition) {
    def.add_pattern(SyntaxPattern::new(r"^\s*-\s+", HighlightGroup::Special, 1).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::highlighter::SyntaxHighlighter;

    fn has_group(spans: &[crate::span::HighlightSpan], group: HighlightGroup) -> bool {
        spans.iter().any(|s| s.group == group)
    }

    #[test]
    fn rust_highlighting() {
        let highlighter = SyntaxHighlighter::new(rust());
        let source = "fn main() { let x = 42; }";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Keyword));
        assert!(has_group(&spans, HighlightGroup::Number));
    }

    #[test]
    fn rust_block_comment_region() {
        let highlighter = SyntaxHighlighter::new(rust());
        let source = "/* multi\nline comment */\nfn x() {}";
        let spans = highlighter.highlight(source);
        let comment_spans: Vec<_> = spans
            .iter()
            .filter(|s| s.group == HighlightGroup::Comment)
            .collect();
        assert_eq!(comment_spans.len(), 2);
    }

    #[test]
    fn c_highlighting() {
        let highlighter = SyntaxHighlighter::new(c());
        let source = "int main(void) { return 0; }";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Type));
        assert!(has_group(&spans, HighlightGroup::Keyword));
    }

    #[test]
    fn cpp_highlighting() {
        let highlighter = SyntaxHighlighter::new(cpp());
        let source = "#include <iostream>\nint main() { std::cout << 42; }";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::PreProc));
        assert!(has_group(&spans, HighlightGroup::Type));
    }

    #[test]
    fn go_highlighting() {
        let highlighter = SyntaxHighlighter::new(go());
        let source = "package main\n\nfunc main() { fmt.Println(42) }";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Keyword));
        assert!(has_group(&spans, HighlightGroup::Number));
    }

    #[test]
    fn java_highlighting() {
        let highlighter = SyntaxHighlighter::new(java());
        let source = "public class Main { public static void main(String[] args) { } }";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Keyword));
        assert!(has_group(&spans, HighlightGroup::Type));
    }

    #[test]
    fn typescript_highlighting() {
        let highlighter = SyntaxHighlighter::new(typescript());
        let source = "const x: number = 42;";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Keyword));
        assert!(has_group(&spans, HighlightGroup::Type));
        assert!(has_group(&spans, HighlightGroup::Number));
    }

    #[test]
    fn json_highlighting() {
        let highlighter = SyntaxHighlighter::new(json());
        let source = r#"{ "key": 42, "flag": true }"#;
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::String));
        assert!(has_group(&spans, HighlightGroup::Number));
        assert!(has_group(&spans, HighlightGroup::Boolean));
    }

    #[test]
    fn html_highlighting() {
        let highlighter = SyntaxHighlighter::new(html());
        let source = "<!DOCTYPE html>\n<div class=\"box\">Hello</div>";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Tag));
        assert!(has_group(&spans, HighlightGroup::String));
    }

    #[test]
    fn html_multiline_comment() {
        let highlighter = SyntaxHighlighter::new(html());
        let source = "<!-- multi\nline comment -->\n<div></div>";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Comment));
    }

    #[test]
    fn css_highlighting() {
        let highlighter = SyntaxHighlighter::new(css());
        let source = ".box { color: #fff; width: 100px; }";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Identifier));
        assert!(has_group(&spans, HighlightGroup::Type));
        assert!(has_group(&spans, HighlightGroup::Number));
    }

    #[test]
    fn sql_highlighting() {
        let highlighter = SyntaxHighlighter::new(sql());
        let source = "SELECT id, name FROM users WHERE active = 1;";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Keyword));
        assert!(has_group(&spans, HighlightGroup::Number));
    }

    #[test]
    fn bash_highlighting() {
        let highlighter = SyntaxHighlighter::new(bash());
        let source = "#!/bin/bash\nif [ $x -eq 42 ]; then echo hi; fi";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Keyword));
        assert!(has_group(&spans, HighlightGroup::Number));
    }

    #[test]
    fn lua_highlighting() {
        let highlighter = SyntaxHighlighter::new(lua());
        let source = "local function greet(name)\n  return 'hello ' .. name\nend";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Keyword));
        assert!(has_group(&spans, HighlightGroup::String));
    }

    #[test]
    fn lua_block_comment_region() {
        let highlighter = SyntaxHighlighter::new(lua());
        let source = "--[[ multi\nline comment ]]\nlocal x = 1";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Comment));
    }

    #[test]
    fn python_highlighting() {
        let highlighter = SyntaxHighlighter::new(python());
        let source = "def foo():\n    return 42";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Keyword));
        assert!(has_group(&spans, HighlightGroup::Number));
    }

    #[test]
    fn python_triple_quoted_region() {
        let highlighter = SyntaxHighlighter::new(python());
        let source = "\"\"\"multi\nline string\"\"\"\nx = 1";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::String));
    }

    #[test]
    fn javascript_highlighting() {
        let highlighter = SyntaxHighlighter::new(javascript());
        let source = "function foo() { return 42; }";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Keyword));
        assert!(has_group(&spans, HighlightGroup::Number));
    }

    #[test]
    fn javascript_template_literal_region() {
        let highlighter = SyntaxHighlighter::new(javascript());
        let source = "const s = `multi\nline string`;";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::String));
    }

    #[test]
    fn markdown_highlighting() {
        let highlighter = SyntaxHighlighter::new(markdown());
        let source = "# Title\n**bold** text";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Title));
        assert!(has_group(&spans, HighlightGroup::Bold));
    }

    #[test]
    fn toml_highlighting() {
        let highlighter = SyntaxHighlighter::new(toml());
        let source = "[section]\nkey = \"value\"";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Type));
        assert!(has_group(&spans, HighlightGroup::String));
    }

    #[test]
    fn yaml_highlighting() {
        let highlighter = SyntaxHighlighter::new(yaml());
        let source = "key: value\n- item";
        let spans = highlighter.highlight(source);
        assert!(has_group(&spans, HighlightGroup::Identifier));
        assert!(has_group(&spans, HighlightGroup::Special));
    }
}
