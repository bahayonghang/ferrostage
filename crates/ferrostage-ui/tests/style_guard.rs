//! Static style guards for the presenter UI crate (`ferrostage-ui`) and root `DESIGN.md`.
//!
//! Enforces:
//! 1. Positive two-weight whitelist (`FontWeight::NORMAL` / `400` and
//!    `FontWeight::SEMIBOLD` / `600` only) across all production Rust sources in
//!    `crates/ferrostage-ui/src` (including short-lived display `identify.rs`,
//!    converged onto the same two-weight boundary) and `DESIGN.md` typography roles.
//! 2. No presenter color literals outside `crates/ferrostage-ui/src/theme.rs`
//!    (apart from explicitly allowlisted non-theme audience/letterbox/blank/media pixels).

use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("ferrostage-ui sits two levels below workspace root")
        .to_path_buf()
}

fn collect_production_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", dir.display()))
        .map(|entry| entry.expect("dir entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_production_rs_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name == "tests.rs" || name.ends_with("_tests.rs") {
                continue;
            }
            out.push(path);
        }
    }
}

/// Returns production source lines `(1-based line_no, raw_line)` after skipping
/// only `#[cfg(test)]` / `#[cfg(all(test, ...))]` annotated items (unit-test
/// modules, test-only helper methods, or test-only fields) while continuing to
/// scan all production code that follows them.
fn production_lines(source: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut skipping = false;
    let mut seen_block = false;
    let mut brace_depth: usize = 0;

    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim_start();
        if !skipping {
            if trimmed.starts_with("#[cfg(test)]") || trimmed.starts_with("#[cfg(all(test,") {
                skipping = true;
                seen_block = false;
                brace_depth = 0;
                continue;
            }
            out.push((line_no, raw_line));
            continue;
        }

        // Still inside an item annotated with `#[cfg(test)]` / `#[cfg(all(test, ...))]`.
        let code = strip_line_comment(raw_line);
        let code_trimmed = code.trim();
        if !seen_block && (code_trimmed.is_empty() || code_trimmed.starts_with("#[")) {
            continue;
        }

        // Track `{`/`}` and terminating `;`/`,` while skipping simple string/char literals.
        let mut chars = code.chars().peekable();
        let mut in_string = false;
        let mut in_char = false;
        let mut escape = false;
        while let Some(ch) = chars.next() {
            if escape {
                escape = false;
                continue;
            }
            if in_string {
                if ch == '\\' {
                    escape = true;
                } else if ch == '"' {
                    in_string = false;
                }
                continue;
            }
            if in_char {
                if ch == '\\' {
                    escape = true;
                } else if ch == '\'' {
                    in_char = false;
                }
                continue;
            }
            match ch {
                '"' => in_string = true,
                '\'' => {
                    if let Some(&next) = chars.peek() {
                        if next == '\\' {
                            in_char = true;
                        } else {
                            let mut look = chars.clone();
                            let _ = look.next();
                            if look.peek() == Some(&'\'') {
                                in_char = true;
                            }
                        }
                    }
                }
                '{' => {
                    seen_block = true;
                    brace_depth += 1;
                }
                '}' if seen_block => {
                    brace_depth = brace_depth.saturating_sub(1);
                    if brace_depth == 0 {
                        skipping = false;
                        break;
                    }
                }
                ';' | ',' if !seen_block => {
                    skipping = false;
                    break;
                }
                _ => {}
            }
        }
    }

    out
}

fn strip_line_comment(line: &str) -> &str {
    line.split("//").next().unwrap_or("")
}

fn check_rust_font_weights(rel_path: &str, source: &str) -> Vec<String> {
    const ALLOWED_VARIANTS: [&str; 2] = ["NORMAL", "SEMIBOLD"];
    let mut violations = Vec::new();

    for (line_no, raw_line) in production_lines(source) {
        let line = strip_line_comment(raw_line);

        // 1. Check every `FontWeight::...` or `FontWeight(...)` token.
        let mut cursor = line;
        while let Some(pos) = cursor.find("FontWeight") {
            let after = &cursor[pos + "FontWeight".len()..];
            if let Some(rest) = after.strip_prefix("::") {
                let ident: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if !ALLOWED_VARIANTS.contains(&ident.as_str()) {
                    violations.push(format!(
                        "{rel_path}:{line_no}: disallowed FontWeight::{ident} (only NORMAL and SEMIBOLD are allowed)"
                    ));
                }
            } else if after.trim_start().starts_with('(') {
                violations.push(format!(
                    "{rel_path}:{line_no}: disallowed raw FontWeight(...) constructor (only FontWeight::NORMAL and FontWeight::SEMIBOLD are allowed)"
                ));
            }
            cursor = after;
        }

        // 2. Check `.font_weight(...)` calls that pass an expression without an allowed variant.
        if let Some(pos) = line.find(".font_weight(") {
            let arg_tail = &line[pos + ".font_weight(".len()..];
            let has_allowed = arg_tail.contains("FontWeight::NORMAL")
                || arg_tail.contains("FontWeight::SEMIBOLD");
            let is_multiline_branch = arg_tail.trim_start().starts_with("if ")
                || arg_tail.trim_start().starts_with("match ");
            if !has_allowed && !is_multiline_branch {
                violations.push(format!(
                    "{rel_path}:{line_no}: .font_weight(...) must explicitly use FontWeight::NORMAL or FontWeight::SEMIBOLD"
                ));
            }
        }

        // 3. Check struct field `weight:` initializers on `gpui::Font`.
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("weight:") {
            let val = rest.trim();
            if !(val.starts_with("gpui::FontWeight::NORMAL")
                || val.starts_with("gpui::FontWeight::SEMIBOLD")
                || val.starts_with("FontWeight::NORMAL")
                || val.starts_with("FontWeight::SEMIBOLD"))
            {
                violations.push(format!(
                    "{rel_path}:{line_no}: Font.weight must explicitly use FontWeight::NORMAL or FontWeight::SEMIBOLD (found `{val}`)"
                ));
            }
        }
    }

    violations
}

fn check_design_md_font_weights(design_md: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let mut in_frontmatter = false;
    let mut in_typography = false;

    for (line_idx, raw_line) in design_md.lines().enumerate() {
        let line_no = line_idx + 1;
        let trimmed = raw_line.trim();
        if line_idx == 0 && trimmed == "---" {
            in_frontmatter = true;
            continue;
        }
        if in_frontmatter && trimmed == "---" {
            break;
        }
        if !in_frontmatter {
            continue;
        }
        if !raw_line.starts_with(' ') && !raw_line.starts_with('\t') {
            in_typography = trimmed == "typography:";
            continue;
        }
        if in_typography && let Some(rest) = trimmed.strip_prefix("fontWeight:") {
            let value = rest.trim().trim_matches('"').trim_matches('\'');
            if value != "400" && value != "600" {
                violations.push(format!(
                    "DESIGN.md:{line_no}: disallowed typography fontWeight `{value}` (only 400 and 600 are allowed)"
                ));
            }
        }
    }

    violations
}

fn is_allowlisted_color_literal(rel_path: &str, line: &str) -> bool {
    let trimmed = line.trim();
    match rel_path {
        // Audience window is strictly isolated from presenter theme tokens:
        // solid black/white curtain and blank covers only.
        "audience.rs" => trimmed == "0x000000" || trimmed == "0xffffff",
        // Thumbnail letterbox and blank-screen preview swatches (pure black/white slide covers).
        "presenter.rs" => {
            trimmed.contains("Surface::Thumbnail(_)).then_some(0x000000)")
                || trimmed.contains("Intent::Black => Some(0x000000)")
                || trimmed.contains("Intent::White => Some(0xFFFFFF)")
        }
        // Out-of-scope slide media playback overlay indicator.
        "slide_surface.rs" => {
            trimmed.contains("rgba(0x202020dd)") || trimmed.contains("gpui::rgb(0xffffff)")
        }
        _ => false,
    }
}

fn contains_hex_color_literal(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i + 8 <= bytes.len() {
        if bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_';
            if prev_ok {
                let mut len = 0;
                while i + 2 + len < bytes.len() && bytes[i + 2 + len].is_ascii_hexdigit() {
                    len += 1;
                }
                let next_ok = i + 2 + len == bytes.len()
                    || (!bytes[i + 2 + len].is_ascii_alphanumeric() && bytes[i + 2 + len] != b'_');
                if (len == 6 || len == 8) && next_ok {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

fn check_color_literals(rel_path: &str, source: &str) -> Vec<String> {
    if rel_path == "theme.rs" {
        return Vec::new();
    }
    const FORBIDDEN_CALLS: [&str; 8] = [
        "hsla(",
        "white()",
        "black()",
        "red()",
        "green()",
        "blue()",
        "yellow()",
        "opaque_grey(",
    ];
    let mut violations = Vec::new();

    for (line_no, raw_line) in production_lines(source) {
        let line = strip_line_comment(raw_line);
        if is_allowlisted_color_literal(rel_path, line) {
            continue;
        }
        if contains_hex_color_literal(line) {
            violations.push(format!(
                "{rel_path}:{line_no}: hex color literal outside theme.rs: `{}`",
                line.trim()
            ));
            continue;
        }
        for call in FORBIDDEN_CALLS {
            if let Some(pos) = line.find(call) {
                let prev = line[..pos].chars().next_back();
                let is_ident_boundary = prev.is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
                if is_ident_boundary {
                    violations.push(format!(
                        "{rel_path}:{line_no}: color constructor `{call}` outside theme.rs"
                    ));
                    break;
                }
            }
        }
    }

    violations
}

#[test]
fn presenter_ui_and_design_md_enforce_two_weight_whitelist() {
    let root = workspace_root();
    let src_dir = root.join("crates/ferrostage-ui/src");
    let mut files = Vec::new();
    collect_production_rs_files(&src_dir, &mut files);
    assert!(
        files.iter().any(|p| p.ends_with("identify.rs")),
        "short-lived identify overlay must be covered by the crate-wide two-weight guard"
    );

    let mut violations = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(&src_dir)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let content = fs::read_to_string(&path).expect("read source file");
        violations.extend(check_rust_font_weights(&rel, &content));
    }

    let design_md = fs::read_to_string(root.join("DESIGN.md")).expect("read root DESIGN.md");
    violations.extend(check_design_md_font_weights(&design_md));

    assert!(
        violations.is_empty(),
        "two-weight whitelist (NORMAL 400 / SEMIBOLD 600) violations:\n{}",
        violations.join("\n")
    );
}

#[test]
fn two_weight_guard_rejects_disallowed_weights_including_non_500_counterexamples() {
    let bad_rust = r#"
        fn bad() {
            let _ = div().font_weight(gpui::FontWeight::MEDIUM);
            let _ = div().font_weight(gpui::FontWeight::BOLD);
            let _ = div().font_weight(gpui::FontWeight::LIGHT);
            let _ = div().font_weight(gpui::FontWeight(650.0));
            let _ = gpui::Font {
                weight: gpui::FontWeight::EXTRA_BOLD,
                ..gpui::font("Segoe UI")
            };
        }
    "#;
    let rust_hits = check_rust_font_weights("sample.rs", bad_rust);
    assert!(
        rust_hits.iter().any(|h| h.contains("MEDIUM")),
        "must reject MEDIUM (500): {rust_hits:?}"
    );
    assert!(
        rust_hits.iter().any(|h| h.contains("BOLD")),
        "must reject BOLD (700): {rust_hits:?}"
    );
    assert!(
        rust_hits.iter().any(|h| h.contains("LIGHT")),
        "must reject LIGHT (300): {rust_hits:?}"
    );
    assert!(
        rust_hits.iter().any(|h| h.contains("FontWeight(...)")),
        "must reject raw FontWeight(650.0): {rust_hits:?}"
    );
    assert!(
        rust_hits.iter().any(|h| h.contains("EXTRA_BOLD")),
        "must reject Font.weight EXTRA_BOLD: {rust_hits:?}"
    );

    let bad_design = "---\ntypography:\n  title:\n    fontWeight: 650\n  num:\n    fontWeight: 700\n  sub:\n    fontWeight: 500\n  ok:\n    fontWeight: 600\n---\n";
    let design_hits = check_design_md_font_weights(bad_design);
    assert_eq!(
        design_hits.len(),
        3,
        "must reject 650, 700, and 500 in DESIGN.md while allowing 600: {design_hits:?}"
    );
}

#[test]
fn presenter_ui_keeps_color_literals_inside_theme_module() {
    let root = workspace_root();
    let src_dir = root.join("crates/ferrostage-ui/src");
    let mut files = Vec::new();
    collect_production_rs_files(&src_dir, &mut files);

    let mut violations = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(&src_dir)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let content = fs::read_to_string(&path).expect("read source file");
        violations.extend(check_color_literals(&rel, &content));
    }

    assert!(
        violations.is_empty(),
        "color literals leaked outside theme.rs:\n{}",
        violations.join("\n")
    );
}

#[test]
fn color_literal_guard_rejects_unallowlisted_literals_outside_theme() {
    let bad = "fn leak() { let _ = gpui::rgb(0xD97757); let _ = gpui::white(); }";
    let hits = check_color_literals("presenter/home_view.rs", bad);
    assert!(
        !hits.is_empty(),
        "guard must flag leaked color literals outside theme.rs"
    );
}

#[test]
fn style_guard_scans_production_code_after_inline_cfg_test_items() {
    let sample = r#"
impl Widget {
    #[cfg(test)]
    pub(crate) fn test_only_helper(&self) {
        let _ = div().font_weight(gpui::FontWeight::BOLD);
        let _ = gpui::rgb(0x112233);
    }

    pub(crate) fn production_after_test_helper(&self) {
        let _ = div().font_weight(gpui::FontWeight::BOLD);
        let _ = gpui::rgb(0xABCDEF);
    }
}

#[cfg(test)]
mod tests {
    fn ignored() {
        let _ = div().font_weight(gpui::FontWeight::MEDIUM);
        let _ = gpui::rgb(0x654321);
    }
}
"#;
    let weight_hits = check_rust_font_weights("presenter/material.rs", sample);
    assert!(
        !weight_hits.is_empty() && weight_hits.iter().all(|h| h.contains(":10:")),
        "must catch production BOLD on line 10 after inline #[cfg(test)] helper while ignoring test blocks: {weight_hits:?}"
    );
    assert!(
        weight_hits.iter().any(|h| h.contains("BOLD")),
        "expected BOLD violation: {weight_hits:?}"
    );

    let color_hits = check_color_literals("presenter/material.rs", sample);
    assert_eq!(
        color_hits.len(),
        1,
        "must catch production hex color after inline #[cfg(test)] helper while ignoring test blocks: {color_hits:?}"
    );
    assert!(
        color_hits[0].contains(":11:"),
        "expected line 11: {color_hits:?}"
    );
}
