//! @file config_render.rs
//! @brief Deterministic tree renderer and table formatter for the configuration CLI `--print` and `--info` commands.
//! @details One shared data-driven renderer (DES-012) emits UTF-8
//!          box-drawing trees from typed `ConfigNode` values for both
//!          display commands; only the heading and detail formatters
//!          differ. Structural edges (`├── `, `└── `) mark real
//!          configuration nodes only; metadata and tables are attached
//!          detail lines carrying the owning node continuation prefix
//!          (DES-013). Tree topology never depends on text width. Every
//!          table is drawn by one measured-width formatter using the
//!          mandated glyph set with rounded corners, the double-line
//!          header separator, and the single-line row separator
//!          (DES-053 to DES-056). Sections are resolved through the public
//!          `config::section` API (DES-058).
//! @satisfies DES-012 DES-013 DES-053 DES-054 DES-055 DES-056 DES-058 REQ-019 REQ-020 REQ-022 REQ-023

use std::io::{self, Write};
use std::path::Path;

use serde_json::Value;
use unicode_width::UnicodeWidthStr;

use super::colors;
use super::config::{self, ConfigError, ConfigPath, ParamSpec, SectionSpec};

/// @brief Ancestor continuation segment: vertical bar plus three spaces.
pub const PREFIX_CONTINUE: &str = "│   ";

/// @brief Ancestor indent segment: exactly four ASCII spaces.
pub const PREFIX_INDENT: &str = "    ";

/// @brief Tree edge marker for a node with a later real sibling.
pub const EDGE_BRANCH: &str = "├── ";

/// @brief Tree edge marker for the final real sibling at a depth.
pub const EDGE_LAST: &str = "└── ";

/// @brief Display heading of the virtual whole-tree root in `--print` mode (never a CLI path).
pub const ROOT_HEADING_PRINT: &str = "Application_Configuration - Current configuration";

/// @brief Display heading of the virtual whole-tree root in `--info` mode (never a CLI path).
pub const ROOT_HEADING_INFO: &str =
    "Application_Configuration - Configuration schema and command reference";

/// @brief Token of the virtual display root (never a CLI path).
const ROOT_TOKEN: &str = "Application_Configuration";

/// @brief Exhaustive glyph whitelist of every table the program prints (DES-053).
/// @details Base glyphs: `╭` `╮` `╰` `╯` rounded outer corners; `─` `│`
///          single-line borders and column separators; `┬` `┴` top and
///          bottom column junctions; `├` `┼` `┤` single-line
///          row-separator junctions. Separator glyphs: `═` `╤` `╧` `╞`
///          `╪` `╡` double-line borders; the header separator uses `╞`
///          `═` `╪` `╡`. Cell content stays plain text: no color or font
///          mandate applies (DES-102).
/// @satisfies DES-053 DES-102
pub const TABLE_GLYPHS: [&str; 17] = [
    "─", "│", "╭", "╮", "╰", "╯", "├", "┤", "┬", "┴", "┼", "═", "╤", "╧", "╞", "╪", "╡",
];

/// @brief Kind of one configuration tree node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    /// @brief Virtual display root of the whole tree (never a CLI path).
    VirtualRoot,
    /// @brief Section (dictionary branch) node.
    Section,
    /// @brief Parameter (leaf) node.
    Parameter,
}

/// @brief Typed tree node of one real configuration element.
/// @details `kind` distinguishes section branches from parameters;
///          `children` holds only real configuration nodes while metadata
///          and tables live in `details` as logical text lines (never
///          rendered with structural edge markers).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigNode {
    /// @brief Canonical schema or CLI token, byte-exact (REQ-022); the virtual root token otherwise.
    pub token: String,
    /// @brief Full canonical path; `None` for the virtual display root.
    pub canonical_path: Option<String>,
    /// @brief Node kind: virtual root, section, or parameter.
    pub kind: NodeKind,
    /// @brief Fully formatted heading line (no tree prefix).
    pub heading: String,
    /// @brief Attached detail logical lines, in display order.
    pub details: Vec<String>,
    /// @brief Ordered real child nodes.
    pub children: Vec<ConfigNode>,
}

impl ConfigNode {
    /// @brief Build one configuration tree node.
    /// @param token Canonical token.
    /// @param canonical_path Full canonical path, or `None` for the virtual root.
    /// @param kind Node kind.
    /// @param heading Fully formatted heading line.
    /// @param details Attached detail logical lines.
    /// @param children Ordered real child nodes.
    /// @return Assembled node.
    pub fn new(
        token: &str,
        canonical_path: Option<String>,
        kind: NodeKind,
        heading: String,
        details: Vec<String>,
        children: Vec<ConfigNode>,
    ) -> Self {
        Self {
            token: token.to_owned(),
            canonical_path,
            kind,
            heading,
            details,
            children,
        }
    }
}

/// @brief Measure the terminal display width of a string.
/// @details Combining characters count zero; East Asian wide and
///          fullwidth characters count two; all others count one
///          (`unicode-width`). Box-drawing glyphs count one. Complexity:
///          O(character count).
/// @param text Text to measure.
/// @return Display width in terminal cells.
pub fn display_width(text: &str) -> usize {
    text.width()
}

/// @brief Render a rectangular box-drawing table (DES-013).
/// @details Column widths derive from the maximum display width of the
///          header and all cells plus one space of padding on each side;
///          every border and row shares identical column boundaries, so
///          `┬`, `┼`, and `┴` align vertically with the `│` separators.
///          Glyph contract (DES-053 to DES-056, DES-102): every table the
///          program prints uses exclusively the DES-053 base glyphs with
///          rounded outer corners `╭` `╮` `╰` `╯`; single-line borders
///          built from `─` with `┬` `┴` top and bottom junctions and `├`
///          `┼` `┤` row-separator junctions; double-line header separator
///          `╞═..╪..═╡` between the header row and the content rows; cell
///          content is plain text with no mandated color or font
///          (DES-102). Complexity: O(rows times columns times cell width).
/// @param headers Column header cells.
/// @param rows Data rows, each holding exactly `headers.len()` cells.
/// @return Physical table lines (borders and rows).
/// @pre Every row holds exactly `headers.len()` cells.
/// @satisfies DES-013 DES-053 DES-054 DES-055 DES-056 DES-102
pub fn format_table(headers: &[&str], rows: &[Vec<String>]) -> Vec<String> {
    let widths: Vec<usize> = headers
        .iter()
        .enumerate()
        .map(|(column, header)| {
            rows.iter()
                .map(|row| display_width(&row[column]))
                .max()
                .unwrap_or(0)
                .max(display_width(header))
        })
        .collect();
    let border = |left: &str, horizontal: &str, middle: &str, right: &str| -> String {
        let segments: Vec<String> = widths
            .iter()
            .map(|width| horizontal.repeat(width + 2))
            .collect();
        format!("{left}{}{right}", segments.join(middle))
    };
    let data_row = |cells: &[String]| -> String {
        let padded: Vec<String> = cells
            .iter()
            .enumerate()
            .map(|(column, cell)| {
                format!(
                    "{cell}{}",
                    " ".repeat(widths[column].saturating_sub(display_width(cell)))
                )
            })
            .collect();
        format!("│ {} │", padded.join(" │ "))
    };
    let header_cells: Vec<String> = headers.iter().map(|header| (*header).to_owned()).collect();
    let mut lines = vec![
        border("╭", "─", "┬", "╮"),
        data_row(&header_cells),
        border("╞", "═", "╪", "╡"),
    ];
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            lines.push(border("├", "─", "┼", "┤"));
        }
        lines.push(data_row(row));
    }
    lines.push(border("╰", "─", "┴", "╯"));
    lines
}

/// @brief Render a node hierarchy with the canonical prefix algorithm.
/// @details Implements the normative traversal (REQ-019): the display root
///          prints without a marker and its attached details use a
///          four-space indent; every real child receives exactly one
///          `├── ` or `└── ` edge preceded by one four-character segment
///          per ancestor that has a later sibling; attached details prepend
///          the same ancestor segments plus exactly one own continuation
///          segment (`│   ` when the node has a later sibling, four spaces
///          otherwise). Detail lines never carry structural edge markers
///          and never add structural depth (DES-012). Complexity: O(total
///          output length).
/// @param root Display root (virtual root or requested subtree root).
/// @return Complete multi-line rendering without trailing newline.
/// @satisfies DES-012 REQ-019
pub fn render_tree(root: &ConfigNode) -> String {
    let mut lines = vec![root.heading.clone()];
    for detail in &root.details {
        lines.push(format!("{PREFIX_INDENT}{detail}"));
    }
    let child_count = root.children.len();
    for (index, child) in root.children.iter().enumerate() {
        emit_node(child, &[], index + 1 == child_count, &mut lines);
    }
    lines.join("\n")
}

/// @brief Emit one real node, its details, then its child nodes.
/// @details Recursive worker of `render_tree`; `ancestor_has_next` holds
///          one entry per actual ancestor recording whether that ancestor
///          has a later sibling (REQ-019 connector grammar). Recursion depth
///          equals the tree depth. Complexity: O(subtree output length).
/// @param node Real configuration node to emit.
/// @param ancestor_has_next Later-sibling flags of the ancestors.
/// @param is_last `true` when `node` is the final sibling at its depth.
/// @param lines Output accumulator, mutated in place.
fn emit_node(
    node: &ConfigNode,
    ancestor_has_next: &[bool],
    is_last: bool,
    lines: &mut Vec<String>,
) {
    let prefix: String = ancestor_has_next
        .iter()
        .map(|&has_next| {
            if has_next {
                PREFIX_CONTINUE
            } else {
                PREFIX_INDENT
            }
        })
        .collect();
    let edge = if is_last { EDGE_LAST } else { EDGE_BRANCH };
    lines.push(format!("{prefix}{edge}{}", node.heading));
    let own_segment = if is_last {
        PREFIX_INDENT
    } else {
        PREFIX_CONTINUE
    };
    let detail_prefix = format!("{prefix}{own_segment}");
    for detail in &node.details {
        lines.push(format!("{detail_prefix}{detail}"));
    }
    let mut child_ancestors = ancestor_has_next.to_vec();
    child_ancestors.push(!is_last);
    let child_count = node.children.len();
    for (index, child) in node.children.iter().enumerate() {
        emit_node(child, &child_ancestors, index + 1 == child_count, lines);
    }
}

/// @brief Encode one string as a compact JSON string literal.
/// @details Mirrors the JSON rendering of values in headings and tables
///          (`"no"`). Complexity: O(text length).
/// @param text Text to encode.
/// @return JSON string literal including the surrounding double quotes.
fn json_string(text: &str) -> String {
    Value::String(text.to_owned()).to_string()
}

/// @brief Build `Sel` and `Value` rows with exactly one active marker.
/// @param param Selection parameter descriptor.
/// @param current Active value token.
/// @return One `[*]` row and `[ ]` rows in enum order.
fn selection_rows(param: &ParamSpec, current: &str) -> Vec<Vec<String>> {
    param
        .enum_values
        .iter()
        .map(|token| {
            let marker = if *token == current { "[*]" } else { "[ ]" };
            vec![marker.to_owned(), json_string(token)]
        })
        .collect()
}

/// @brief Build the `Meaning` cell text for one enum token.
/// @details Tokens present in `colors::palette` (REQ-040) render the ANSI
///          SGR code and color name; non-palette tokens degrade to a
///          neutral `-` cell so the `Allowed Values` table stays
///          schema-generic for every Selection parameter (DES-010).
///          Complexity: O(1).
/// @param token Selection enum token of the documented parameter.
/// @return `ANSI SGR <code> (<color name>)` for palette tokens; `-` otherwise.
/// @satisfies DES-010 REQ-040 REQ-042
pub fn color_meaning(token: &str) -> String {
    match colors::palette().get(token).and_then(Value::as_str) {
        Some(prefix) => format!(
            "ANSI SGR {} ({})",
            &prefix[2..prefix.len() - 1],
            token.replace('_', " ")
        ),
        None => "-".to_owned(),
    }
}

/// @brief Read the current value of one parameter from a schema-shaped payload.
/// @details Falls back to the schema default when the member is absent or
///          not a string. Complexity: O(1).
/// @param payload Schema-shaped configuration payload.
/// @param section_token Owning section token.
/// @param param Target parameter descriptor.
/// @return Current value token.
fn current_value<'a>(payload: &'a Value, section_token: &str, param: &ParamSpec) -> &'a str {
    payload[section_token][param.token]
        .as_str()
        .unwrap_or(param.default)
}

/// @brief Build the shared section heading of `--print` and `--info`.
/// @details Shape `<token> - [Path: <canonical path>] <description>` (REQ-019).
/// @param section Section schema descriptor.
/// @return Heading line without tree prefix.
fn section_heading(section: &SectionSpec) -> String {
    format!(
        "{} - [Path: {}] {}",
        section.token, section.token, section.description
    )
}

/// @brief Build a `--print` node for one section with parameter children.
/// @param section Section schema descriptor.
/// @param payload Schema-shaped current configuration values.
/// @return Section node carrying parameter child nodes.
/// @satisfies REQ-019
pub fn build_print_section(section: &SectionSpec, payload: &Value) -> ConfigNode {
    let children = section
        .params
        .iter()
        .map(|param| {
            build_print_parameter(section, param, current_value(payload, section.token, param))
        })
        .collect();
    ConfigNode::new(
        section.token,
        Some(section.token.to_owned()),
        NodeKind::Section,
        section_heading(section),
        Vec::new(),
        children,
    )
}

/// @brief Build a `--print` node for one selection parameter.
/// @details Heading shows `Token = <JSON value>` plus `(default)` or
///          `(custom | default: <JSON default>)`; the attached `Sel` and
///          `Value` table lists exactly one `[*]` active row (REQ-019).
/// @param section Owning section descriptor.
/// @param param Parameter schema descriptor.
/// @param value Current value token.
/// @return Parameter node with table detail lines.
/// @satisfies REQ-019
pub fn build_print_parameter(section: &SectionSpec, param: &ParamSpec, value: &str) -> ConfigNode {
    let status = if value == param.default {
        "(default)".to_owned()
    } else {
        format!("(custom | default: {})", json_string(param.default))
    };
    ConfigNode::new(
        param.token,
        Some(format!("{}:{}", section.token, param.token)),
        NodeKind::Parameter,
        format!(
            "{} = {value_json} {status}",
            param.token,
            value_json = json_string(value)
        ),
        format_table(&["Sel", "Value"], &selection_rows(param, value)),
        Vec::new(),
    )
}

/// @brief Build an `--info` node for one fixed-schema section.
/// @details Metadata precedes real children: a complete `Full overwrite`
///          command with a schema-valid sample object and a complete
///          `Reset block` command (REQ-020).
/// @param section Section schema descriptor.
/// @return Section node with metadata details and children.
/// @satisfies REQ-020
pub fn build_info_section(section: &SectionSpec) -> ConfigNode {
    let overwrite_sample = config::default_config()[section.token].to_string();
    let details = vec![
        format!(
            "Full overwrite : --set {} '{overwrite_sample}'",
            section.token
        ),
        format!("Reset block : --unset {}", section.token),
    ];
    let children = section
        .params
        .iter()
        .map(|param| build_info_parameter(section, param))
        .collect();
    ConfigNode::new(
        section.token,
        Some(section.token.to_owned()),
        NodeKind::Section,
        section_heading(section),
        details,
        children,
    )
}

/// @brief Build an `--info` node for one selection parameter.
/// @details Heading reads `Token - [Type: constraints] description`;
///          attached details are the `Default` line with its restore
///          command, a complete shell-valid `Set cmd` using a real
///          schema-valid example value, and the `Allowed Values` table
///          (REQ-020).
/// @param section Owning section descriptor.
/// @param param Parameter schema descriptor.
/// @return Parameter node with documentation details.
/// @satisfies REQ-020
pub fn build_info_parameter(section: &SectionSpec, param: &ParamSpec) -> ConfigNode {
    let canonical_path = format!("{}:{}", section.token, param.token);
    let heading = format!(
        "{} - [{}: {}] {}",
        param.token,
        param.type_label,
        param.constraints(),
        param.description
    );
    let allowed_rows: Vec<Vec<String>> = param
        .enum_values
        .iter()
        .map(|token| {
            let is_default = if *token == param.default {
                "default"
            } else {
                ""
            };
            vec![
                (*token).to_owned(),
                is_default.to_owned(),
                color_meaning(token),
            ]
        })
        .collect();
    let mut details = vec![
        format!(
            "Default : {} (restored via: --unset {canonical_path})",
            json_string(param.default)
        ),
        format!("Set cmd : --set {canonical_path} {}", param.default),
        "Allowed Values:".to_owned(),
    ];
    details.extend(format_table(
        &["Value", "Default", "Meaning"],
        &allowed_rows,
    ));
    ConfigNode::new(
        param.token,
        Some(canonical_path),
        NodeKind::Parameter,
        heading,
        details,
        Vec::new(),
    )
}

/// @brief Build the display root for `--print`.
/// @details Without a path the virtual `Application_Configuration` root
///          carries the schema sections as children; with a canonical path
///          the requested node becomes the unconnected display root
///          followed by its real descendants, without invented ancestors
///          (REQ-019).
/// @param payload Schema-shaped current configuration.
/// @param path Raw canonical path, or `None` for the whole tree.
/// @return Display root node.
/// @exception ConfigError When `config::resolve_path` rejects the path (REQ-022).
/// @satisfies REQ-019 REQ-022 DES-058
pub fn build_print_root(payload: &Value, path: Option<&str>) -> Result<ConfigNode, ConfigError> {
    match path {
        None => Ok(ConfigNode::new(
            ROOT_TOKEN,
            None,
            NodeKind::VirtualRoot,
            ROOT_HEADING_PRINT.to_owned(),
            Vec::new(),
            config::SCHEMA
                .iter()
                .map(|section| build_print_section(section, payload))
                .collect(),
        )),
        Some(path) => match config::resolve_path(path)? {
            ConfigPath::Section(section) => Ok(build_print_section(section, payload)),
            ConfigPath::Parameter { section, param } => Ok(build_print_parameter(
                section,
                param,
                current_value(payload, section.token, param),
            )),
        },
    }
}

/// @brief Build the display root for `--info`.
/// @details Same node set as `--print` with documentation headings and
///          detail formatters; a requested path renders that node as the
///          unconnected display root with its descendants (REQ-020).
/// @param path Raw canonical path, or `None` for the whole schema.
/// @return Display root node.
/// @exception ConfigError When `config::resolve_path` rejects the path (REQ-022).
/// @satisfies REQ-020 REQ-022 DES-058
pub fn build_info_root(path: Option<&str>) -> Result<ConfigNode, ConfigError> {
    match path {
        None => Ok(ConfigNode::new(
            ROOT_TOKEN,
            None,
            NodeKind::VirtualRoot,
            ROOT_HEADING_INFO.to_owned(),
            Vec::new(),
            config::SCHEMA.iter().map(build_info_section).collect(),
        )),
        Some(path) => match config::resolve_path(path)? {
            ConfigPath::Section(section) => Ok(build_info_section(section)),
            ConfigPath::Parameter { section, param } => Ok(build_info_parameter(section, param)),
        },
    }
}

/// @brief Load the display payload and render one configuration tree.
/// @details Shared prologue of `--print` and `--info`: validates the
///          operand count against `flag`, bootstraps storage, loads the
///          schema-shaped display view (stale-schema tolerant, TST-008),
///          builds the display tree, and renders it. Complexity: O(file
///          length + output length).
/// @param args CLI argument tokens excluding the program name.
/// @param flag Command flag selecting the builder (`--print` or `--info`).
/// @param config_file Global configuration file path.
/// @param build Builder turning the payload and the optional path into the display root.
/// @return Rendered tree text without trailing newline.
/// @exception ConfigError On operand, file, path, or rendering failures.
fn render_tree_command(
    args: &[String],
    flag: &str,
    config_file: &Path,
    build: impl Fn(&Value, Option<&str>) -> Result<ConfigNode, ConfigError>,
) -> Result<String, ConfigError> {
    let operands = config::operand_values(args, flag, 0, 1)?;
    config::ensure_bootstrapped(config_file)?;
    let payload = config::load_display(config_file)?;
    let root = build(&payload, operands.first().map(String::as_str))?;
    Ok(render_tree(&root))
}

/// @brief Execute `--print [Path]` (REQ-019).
/// @details Bootstraps storage, loads the schema-shaped display view via
///          `config::load_display` so content persisted by an older schema
///          version never blocks rendering (DES-010, TST-008), builds the
///          display tree, and prints the rendering on the success writer;
///          genuine failures (absent, unreadable, malformed JSON, or
///          non-object file; invalid operands or paths) print nothing on
///          the success writer and report one diagnostic with exit 1
///          (REQ-023).
/// @param args CLI argument tokens excluding the program name.
/// @param config_file Global configuration file path.
/// @param out Writer receiving the tree on success.
/// @param err Writer receiving the diagnostic on failure.
/// @return `Ok(0)` on success; `Ok(1)` on failure.
/// @exception io::Error When a writer fails.
/// @satisfies REQ-019 REQ-023
pub fn handle_print(
    args: &[String],
    config_file: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    match render_tree_command(args, "--print", config_file, build_print_root) {
        Ok(text) => {
            writeln!(out, "{text}")?;
            Ok(0)
        }
        Err(error) => config::fail(&error, err),
    }
}

/// @brief Execute `--info [Path]` (REQ-020).
/// @details Shares the renderer with `--print` and loads the same
///          schema-shaped display view so content persisted by an older
///          schema version never blocks rendering (DES-010, TST-008);
///          renders schema documentation with defaults and complete command
///          examples; genuine failures print nothing on the success writer
///          and report one diagnostic with exit 1 (REQ-023).
/// @param args CLI argument tokens excluding the program name.
/// @param config_file Global configuration file path.
/// @param out Writer receiving the tree on success.
/// @param err Writer receiving the diagnostic on failure.
/// @return `Ok(0)` on success; `Ok(1)` on failure.
/// @exception io::Error When a writer fails.
/// @satisfies REQ-020 REQ-023
pub fn handle_info(
    args: &[String],
    config_file: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    match render_tree_command(args, "--info", config_file, |_, path| build_info_root(path)) {
        Ok(text) => {
            writeln!(out, "{text}")?;
            Ok(0)
        }
        Err(error) => config::fail(&error, err),
    }
}
