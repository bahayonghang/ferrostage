//! Presenter-only preferences model. The schema parser remains the range authority.
use crate::display_settings::DisplayDraft;
use ferrostage_settings::{Keybindings, Settings};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Category {
    #[default]
    General,
    Displays,
    Presenter,
    Timer,
    Pointer,
    Keys,
    Advanced,
    About,
}
impl Category {
    pub const ALL: [Self; 8] = [
        Self::General,
        Self::Displays,
        Self::Presenter,
        Self::Timer,
        Self::Pointer,
        Self::Keys,
        Self::Advanced,
        Self::About,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Displays => "displays",
            Self::Presenter => "presenter",
            Self::Timer => "timer",
            Self::Pointer => "pointer",
            Self::Keys => "keys",
            Self::Advanced => "advanced",
            Self::About => "about",
        }
    }
}
#[derive(Clone, Copy)]
pub enum Kind {
    Toggle,
    FontFamily,
    Choice(&'static [&'static str]),
    Number {
        min: f64,
        max: f64,
        step: f64,
        integer: bool,
    },
    Color,
}
#[derive(Clone, Copy)]
pub struct Field {
    pub id: &'static str,
    pub category: Category,
    pub kind: Kind,
}
macro_rules! field {
    ($id:literal, $category:ident, $kind:expr) => {
        Field {
            id: $id,
            category: Category::$category,
            kind: $kind,
        }
    };
}
use Kind::*;
pub const FIELDS: &[Field] = &[
    field!("hot_reload.enabled", Advanced, Toggle),
    field!(
        "hot_reload.debounce_ms",
        Advanced,
        Number {
            min: 1.,
            max: 10000.,
            step: 50.,
            integer: true
        }
    ),
    field!("general.language", General, Choice(&["zh-CN", "en-US"])),
    field!(
        "general.theme",
        General,
        Choice(&["light", "dark", "black", "system"])
    ),
    field!(
        "general.backdrop",
        General,
        Choice(&["mica", "mica_alt", "vibrancy", "solid"])
    ),
    field!("general.ui_font_family", General, FontFamily),
    field!(
        "general.ui_font_size",
        General,
        Number {
            min: *ferrostage_settings::UI_FONT_SIZE_RANGE.start() as f64,
            max: *ferrostage_settings::UI_FONT_SIZE_RANGE.end() as f64,
            step: 1.,
            integer: true,
        }
    ),
    field!("general.reopen_last_document", General, Toggle),
    field!(
        "general.recent_files_limit",
        General,
        Number {
            min: 1.,
            max: 100.,
            step: 1.,
            integer: true
        }
    ),
    field!("display.audience_fullscreen", Displays, Toggle),
    field!("display.audience_click_to_advance", Displays, Toggle),
    field!("display.presenter_start_fullscreen", Displays, Toggle),
    field!(
        "presenter.next_slide_ratio",
        Presenter,
        Number {
            min: 0.05,
            max: 1.,
            step: 0.01,
            integer: false
        }
    ),
    field!(
        "presenter.notes_ratio",
        Presenter,
        Number {
            min: 0.55,
            max: 0.8,
            step: 0.01,
            integer: false
        }
    ),
    field!(
        "presenter.notes_font_scale",
        Presenter,
        Number {
            min: 0.1,
            max: 8.,
            step: 0.1,
            integer: false
        }
    ),
    field!("presenter.show_clock", Presenter, Toggle),
    field!(
        "presenter.grid_columns",
        Presenter,
        Number {
            min: 1.,
            max: 4.,
            step: 1.,
            integer: true
        }
    ),
    field!(
        "presenter.grid_visible_pages",
        Presenter,
        Number {
            min: 1.,
            max: 16.,
            step: 1.,
            integer: true
        }
    ),
    field!("timer.mode", Timer, Choice(&["count_up", "count_down"])),
    field!(
        "timer.target_minutes",
        Timer,
        Number {
            min: 1.,
            max: 240.,
            step: 1.,
            integer: true
        }
    ),
    field!(
        "timer.warn_yellow_remaining_min",
        Timer,
        Number {
            min: 1.,
            max: 120.,
            step: 1.,
            integer: true
        }
    ),
    field!(
        "timer.warn_red_remaining_min",
        Timer,
        Number {
            min: 0.,
            max: 120.,
            step: 1.,
            integer: true
        }
    ),
    field!("pointer.laser_color_bgra", Pointer, Color),
    field!(
        "pointer.laser_radius_norm",
        Pointer,
        Number {
            min: 0.001,
            max: 0.25,
            step: 0.001,
            integer: false
        }
    ),
    field!("pointer.pen_color_bgra", Pointer, Color),
    field!(
        "pointer.pen_width_norm",
        Pointer,
        Number {
            min: 0.001,
            max: 0.25,
            step: 0.001,
            integer: false
        }
    ),
    field!(
        "pointer.highlighter_alpha",
        Pointer,
        Number {
            min: 0.,
            max: 1.,
            step: 0.05,
            integer: false
        }
    ),
    field!(
        "cache.l1_gpu_mib",
        Advanced,
        Number {
            min: 1.,
            max: 2048.,
            step: 16.,
            integer: true
        }
    ),
    field!(
        "cache.l2_cpu_mib",
        Advanced,
        Number {
            min: 1.,
            max: 4096.,
            step: 32.,
            integer: true
        }
    ),
    field!(
        "cache.l3_thumb_mib",
        Advanced,
        Number {
            min: 1.,
            max: 1024.,
            step: 16.,
            integer: true
        }
    ),
    field!("general.debug_overlay", Advanced, Toggle),
    field!(
        "media.max_decode_height",
        Advanced,
        Number {
            min: 1.,
            max: 2160.,
            step: 120.,
            integer: true
        }
    ),
];
#[derive(Clone, Debug, Default)]
pub struct PanelState {
    pub category: Category,
    pub edit: Option<(&'static str, String)>,
    pub recording: Option<&'static str>,
    pub display: Option<DisplayDraft>,
    pub error: Option<String>,
    pub confirm_reset: bool,
    pub changelog_open: bool,
    pub font_picker: Option<FontPicker>,
}
#[derive(Clone, Debug, Default)]
pub struct FontPicker {
    pub filter: String,
    pub selected: usize,
}
impl FontPicker {
    pub fn matches<'a>(&self, families: &'a [String]) -> Vec<&'a str> {
        let filter = self.filter.to_lowercase();
        families
            .iter()
            .filter(|family| filter.is_empty() || family.to_lowercase().contains(&filter))
            .map(String::as_str)
            .collect()
    }
    pub fn open(families: &[String], current: &str) -> Self {
        Self {
            filter: String::new(),
            selected: families
                .iter()
                .position(|family| family.eq_ignore_ascii_case(current))
                .unwrap_or(0),
        }
    }
}

fn table(settings: &Settings) -> Result<toml::Table, String> {
    toml::Table::try_from(settings).map_err(|error| error.to_string())
}
fn locate(id: &str) -> Result<(&str, &str), String> {
    id.split_once('.').ok_or_else(|| "Unknown setting".into())
}
pub fn value(settings: &Settings, field: Field) -> String {
    let Ok(table) = table(settings) else {
        return String::new();
    };
    let Ok((section, key)) = locate(field.id) else {
        return String::new();
    };
    let value = &table[section][key];
    if matches!(field.kind, Color)
        && let Some(channels) = value.as_array()
    {
        return format!(
            "{:02X}{:02X}{:02X}{:02X}",
            channels[2].as_integer().unwrap_or(0),
            channels[1].as_integer().unwrap_or(0),
            channels[0].as_integer().unwrap_or(0),
            channels[3].as_integer().unwrap_or(0)
        );
    }
    match value {
        toml::Value::String(text) => text.clone(),
        _ => value.to_string(),
    }
}
/// Invalid input is rejected, never silently replaced by schema defaults.
pub fn edit(settings: &Settings, id: &str, input: &str) -> Result<Settings, String> {
    let field = FIELDS
        .iter()
        .find(|field| field.id == id)
        .ok_or("Unknown setting")?;
    let mut table = table(settings)?;
    if matches!(field.kind, FontFamily) && input.chars().any(char::is_control) {
        return Err("Font family cannot contain control characters".into());
    }
    let input = input.trim();
    let value = match field.kind {
        Toggle => toml::Value::Boolean(input.parse().map_err(|_| "Expected true or false")?),
        Choice(_) | FontFamily => toml::Value::String(input.into()),
        Number { integer: true, .. } => {
            toml::Value::Integer(input.parse().map_err(|_| "Expected an integer")?)
        }
        Number { integer: false, .. } => {
            toml::Value::Float(input.parse().map_err(|_| "Expected a number")?)
        }
        Color => {
            let raw = input.trim_start_matches('#');
            if raw.len() != 8 || !raw.is_ascii() {
                return Err("Expected RRGGBBAA hexadecimal color".into());
            }
            let rgba = (0..4)
                .map(|i| u8::from_str_radix(&raw[i * 2..i * 2 + 2], 16))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| "Expected RRGGBBAA hexadecimal color")?;
            toml::Value::Array(
                [rgba[2], rgba[1], rgba[0], rgba[3]]
                    .into_iter()
                    .map(|v| toml::Value::Integer(i64::from(v)))
                    .collect(),
            )
        }
    };
    let (section, key) = locate(id)?;
    table[section]
        .as_table_mut()
        .ok_or("Invalid section")?
        .insert(key.into(), value);
    let outcome =
        ferrostage_settings::from_toml(&toml::to_string(&table).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    // Existing shortcut diagnostics are allowed; invalid values and coupled
    // timer bounds are rejected instead of adopting the loader's fallback.
    if let Some(warning) = outcome
        .warnings
        .iter()
        .find(|w| w.key == id || (section == "timer" && w.key.starts_with("timer.")))
    {
        return Err(warning.reason.clone());
    }
    let mut next = outcome.settings;
    next.display.monitors = settings.display.monitors.clone();
    Ok(next)
}
/// Display real history context without inventing metadata or changing order.
pub fn recent_copy(path: &str) -> (String, String) {
    let file = std::path::Path::new(path);
    let name = file
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.into());
    let parent = file
        .parent()
        .map(|parent| parent.to_string_lossy().into_owned())
        .unwrap_or_default();
    (name, parent)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PathRoot {
    Relative,
    UnixRoot,
    UncRoot,
    Drive,
}

struct ParsedRecentPath<'a> {
    filename: &'a str,
    parents: Vec<&'a str>,
    root: PathRoot,
    sep: char,
}

fn parse_recent_path(raw: &str) -> ParsedRecentPath<'_> {
    let sep = if raw.contains('\\') { '\\' } else { '/' };
    let (root, rest) = if raw.starts_with(r"\\") || raw.starts_with("//") {
        (PathRoot::UncRoot, raw.trim_start_matches(['\\', '/']))
    } else if raw.len() >= 2 && raw.as_bytes()[0].is_ascii_alphabetic() && raw.as_bytes()[1] == b':'
    {
        (PathRoot::Drive, raw)
    } else if raw.starts_with('/') || raw.starts_with('\\') {
        (PathRoot::UnixRoot, raw.trim_start_matches(['/', '\\']))
    } else {
        (PathRoot::Relative, raw)
    };
    let mut segments: Vec<&str> = rest
        .split(['/', '\\'])
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect();
    if root == PathRoot::Drive && segments.len() == 1 && segments[0].len() > 2 {
        let (drive, file) = segments[0].split_at(2);
        return ParsedRecentPath {
            filename: file,
            parents: vec![drive],
            root,
            sep,
        };
    }
    if segments.is_empty() || (root == PathRoot::Drive && segments.len() == 1) {
        return ParsedRecentPath {
            filename: raw,
            parents: Vec::new(),
            root,
            sep,
        };
    }
    let filename = segments.pop().unwrap_or(raw);
    ParsedRecentPath {
        filename,
        parents: segments,
        root,
        sep,
    }
}

/// Extract the filename segment across both Windows `\` and Unix `/` paths
/// without mutating the underlying path string.
pub fn recent_filename(path: &str) -> String {
    parse_recent_path(path).filename.to_owned()
}

fn char_display_cols(ch: char) -> usize {
    let code = ch as u32;
    if matches!(
        code,
        0x1100..=0x115F
            | 0x2E80..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE6F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x20000..=0x2FFFD
            | 0x30000..=0x3FFFD
    ) {
        2
    } else {
        1
    }
}

fn str_display_cols(text: &str) -> usize {
    text.chars().map(char_display_cols).sum()
}

fn middle_elide(text: &str, max_cols: usize) -> String {
    if str_display_cols(text) <= max_cols {
        return text.to_owned();
    }
    if max_cols <= 1 {
        return "…".into();
    }
    let kept = max_cols - 1;
    let head_budget = kept / 2;
    let tail_budget = kept - head_budget;

    let chars: Vec<(char, usize)> = text.chars().map(|ch| (ch, char_display_cols(ch))).collect();
    let mut head = String::new();
    let mut head_cols = 0usize;
    let mut head_count = 0usize;
    for &(ch, cols) in &chars {
        if head_cols + cols > head_budget {
            break;
        }
        head.push(ch);
        head_cols += cols;
        head_count += 1;
    }

    let mut tail_chars = Vec::new();
    let mut tail_cols = 0usize;
    for &(ch, cols) in chars[head_count..].iter().rev() {
        if tail_cols + cols > tail_budget {
            break;
        }
        tail_chars.push(ch);
        tail_cols += cols;
    }
    tail_chars.reverse();
    let tail: String = tail_chars.into_iter().collect();
    format!("{head}…{tail}")
}

fn compact_pair(first: &str, last: &str, sep_str: &str, prefix: &str, max_cols: usize) -> String {
    let fixed = str_display_cols(prefix) + str_display_cols(sep_str);
    let rem = max_cols.saturating_sub(fixed);
    if rem < 4 {
        let joined = format!("{prefix}{first}{sep_str}{last}");
        return middle_elide(&joined, max_cols);
    }
    let first_cols = str_display_cols(first);
    let last_cols = str_display_cols(last);
    let half = rem / 2;
    let (first_budget, last_budget) = if last_cols <= half {
        (rem - last_cols, last_cols)
    } else if first_cols <= half {
        (first_cols, rem - first_cols)
    } else {
        (half, rem - half)
    };
    format!(
        "{prefix}{}{sep_str}{}",
        middle_elide(first, first_budget),
        middle_elide(last, last_budget)
    )
}

fn format_distinguishing_parent(
    parsed: &ParsedRecentPath<'_>,
    mut keep_segments: usize,
    max_cols: usize,
) -> String {
    if parsed.parents.is_empty() {
        return match parsed.root {
            PathRoot::UnixRoot => parsed.sep.to_string(),
            PathRoot::UncRoot => format!("{}{}", parsed.sep, parsed.sep),
            PathRoot::Relative | PathRoot::Drive => String::new(),
        };
    }
    if parsed.root == PathRoot::Drive && parsed.parents.len() == 1 {
        return format!("{}{}", parsed.parents[0], parsed.sep);
    }
    // Never replace a lone Windows drive letter (`C:`) with `…`; showing `C:\dir`
    // is both clearer and practically identical in width.
    if parsed.root == PathRoot::Drive && parsed.parents.len().saturating_sub(keep_segments) == 1 {
        keep_segments = parsed.parents.len();
    }
    let omitted = parsed.parents.len().saturating_sub(keep_segments);
    let tail = &parsed.parents[omitted..];
    let sep = parsed.sep;
    let sep_str = sep.to_string();
    let prefix = if omitted > 0 {
        format!("…{sep}")
    } else {
        match parsed.root {
            PathRoot::UnixRoot => sep_str.clone(),
            PathRoot::UncRoot => format!("{sep}{sep}"),
            PathRoot::Drive | PathRoot::Relative => String::new(),
        }
    };

    let full = format!("{prefix}{}", tail.join(&sep_str));
    if max_cols == 0 || str_display_cols(&full) <= max_cols {
        return full;
    }

    match tail.len() {
        0 => String::new(),
        1 => {
            let prefix_cols = str_display_cols(&prefix);
            let seg_budget = max_cols.saturating_sub(prefix_cols);
            if seg_budget >= 3 {
                format!("{prefix}{}", middle_elide(tail[0], seg_budget))
            } else {
                middle_elide(&full, max_cols)
            }
        }
        2 => compact_pair(tail[0], tail[1], &sep_str, &prefix, max_cols),
        _ => {
            let middle_sep = format!("{sep}…{sep}");
            let first = tail[0];
            let last = tail[tail.len() - 1];
            let collapsed = format!("{prefix}{first}{middle_sep}{last}");
            if str_display_cols(&collapsed) <= max_cols {
                collapsed
            } else {
                compact_pair(first, last, &middle_sep, &prefix, max_cols)
            }
        }
    }
}

/// Compute the shortest distinguishing parent path suffix for each visible recent
/// file without mutating the underlying paths.
///
/// When multiple visible entries share the same filename (even inside identically
/// named leaf directories such as `.../alpha/out/slides.pdf` vs `.../beta/out/slides.pdf`),
/// each colliding entry expands upward until reaching its first differing ancestor
/// segment while eliding shared ancestor prefixes. When narrow widths (`max_cols > 0`)
/// require compaction, intermediate identical segments collapse first and long segments
/// middle-elide so both the distinguishing ancestor and leaf remain legible.
pub fn distinguishing_parent_labels(paths: &[&str], max_cols: usize) -> Vec<String> {
    let parsed: Vec<ParsedRecentPath<'_>> =
        paths.iter().map(|path| parse_recent_path(path)).collect();
    parsed
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            if entry.parents.is_empty() {
                return format_distinguishing_parent(entry, 0, max_cols);
            }
            let mut keep = 1usize;
            while keep < entry.parents.len() {
                let suffix = &entry.parents[entry.parents.len() - keep..];
                let collides = parsed.iter().enumerate().any(|(peer_idx, peer)| {
                    peer_idx != index
                        && peer.filename.eq_ignore_ascii_case(entry.filename)
                        && peer.parents.len() >= keep
                        && &peer.parents[peer.parents.len() - keep..] == suffix
                });
                if !collides {
                    break;
                }
                keep += 1;
            }
            format_distinguishing_parent(entry, keep, max_cols)
        })
        .collect()
}

pub fn bindings_mut<'a>(keys: &'a mut Keybindings, action: &str) -> Option<&'a mut Vec<String>> {
    Some(match action {
        "next" => &mut keys.next,
        "previous" => &mut keys.previous,
        "start_presentation" => &mut keys.start_presentation,
        "stop_presentation" => &mut keys.stop_presentation,
        "blank_black" => &mut keys.blank_black,
        "blank_white" => &mut keys.blank_white,
        "swap_screens" => &mut keys.swap_screens,
        "toggle_laser" => &mut keys.toggle_laser,
        "toggle_pen" => &mut keys.toggle_pen,
        "jump" => &mut keys.jump,
        "return_position" => &mut keys.return_position,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_edits_reject_fallbacks_and_keep_unrelated_values() {
        let mut settings = Settings::default();
        settings.keybindings.next = vec!["F6".into()];
        for (id, value) in [
            ("presenter.grid_columns", "5"),
            ("presenter.notes_ratio", "NaN"),
            ("timer.warn_yellow_remaining_min", "0"),
            ("pointer.laser_color_bgra", "bad"),
            ("cache.l1_gpu_mib", "0"),
            ("general.theme", "rainbow"),
            ("general.backdrop", "acrylic"),
            ("general.ui_font_size", "25"),
            ("general.ui_font_size", "16.5"),
            ("general.ui_font_family", "bad\nfamily"),
            ("display.audience_click_to_advance", "invalid"),
        ] {
            assert!(edit(&settings, id, value).is_err(), "{id}");
        }
        let next = edit(&settings, "pointer.laser_color_bgra", "112233AA").unwrap();
        assert_eq!(next.pointer.laser_color_bgra, [0x33, 0x22, 0x11, 0xAA]);
        assert_eq!(next.keybindings, settings.keybindings);
        let next = edit(&next, "display.audience_click_to_advance", "false").unwrap();
        assert!(!next.display.audience_click_to_advance);
        let next = edit(&next, "general.theme", "black").unwrap();
        assert_eq!(next.general.theme, ferrostage_settings::Theme::Black);
        let next = edit(&next, "general.backdrop", "mica_alt").unwrap();
        assert_eq!(
            next.general.backdrop,
            ferrostage_settings::Backdrop::MicaAlt
        );
        let next = edit(&next, "presenter.grid_visible_pages", "13").unwrap();
        assert_eq!(next.presenter.grid_visible_pages, 13);
        assert_eq!(next.presenter.grid_columns, settings.presenter.grid_columns);
        for field in FIELDS {
            assert!(
                matches!(field.kind, FontFamily) || !value(&next, *field).is_empty(),
                "{}",
                field.id
            );
        }
    }
    #[test]
    fn font_filter_and_history_keep_real_values() {
        let picker = FontPicker {
            filter: "YaHEi".into(),
            selected: 0,
        };
        let families = vec!["Arial".into(), "Microsoft YaHei UI".into()];
        assert_eq!(picker.matches(&families), vec!["Microsoft YaHei UI"]);
        let (a, parent_a) = recent_copy("alpha/same.pdf");
        let (b, parent_b) = recent_copy("beta/same.pdf");
        assert_eq!(a, b);
        assert_ne!(parent_a, parent_b);
    }
    #[test]
    fn recent_limit_trims_and_coupled_timer_validation_is_atomic() {
        let mut settings = Settings::default();
        settings.general.recent_files = vec!["a.pdf".into(), "b.pdf".into(), "c.pdf".into()];
        settings.general.recent_opened_at = std::collections::BTreeMap::from([
            ("a.pdf".into(), 10),
            ("b.pdf".into(), 20),
            ("c.pdf".into(), 30),
        ]);
        let next = edit(&settings, "general.recent_files_limit", "1").unwrap();
        assert_eq!(next.general.recent_files, vec!["a.pdf"]);
        assert_eq!(
            next.general.recent_opened_at,
            std::collections::BTreeMap::from([("a.pdf".into(), 10)])
        );
        assert!(
            edit(
                &settings,
                "timer.warn_red_remaining_min",
                &settings.timer.warn_yellow_remaining_min.to_string()
            )
            .is_err()
        );
        let next = edit(&settings, "timer.target_minutes", "42").unwrap();
        assert_eq!(next.timer.target_minutes, 42);
    }

    #[test]
    fn distinguishing_parent_labels_separates_same_leaf_projects_prefixes_and_narrow_widths() {
        // 1. Same filename AND same leaf directory across different projects (Unix).
        let unix_same_leaf = distinguishing_parent_labels(
            &[
                "/talks/workspace/2026/alpha/out/slides.pdf",
                "/talks/workspace/2026/beta/out/slides.pdf",
            ],
            40,
        );
        assert_eq!(unix_same_leaf, vec!["…/alpha/out", "…/beta/out"]);

        // 2. Same filename AND same leaf directory across different projects (Windows).
        let win_same_leaf = distinguishing_parent_labels(
            &[
                r"C:\work\client-a\build\deck.pdf",
                r"C:\work\client-b\build\deck.pdf",
            ],
            40,
        );
        assert_eq!(
            win_same_leaf,
            vec![r"…\client-a\build", r"…\client-b\build"]
        );

        // 3. Ordinary same-name with different immediate parent directories.
        let ordinary_same_name = distinguishing_parent_labels(
            &[
                r"C:\talks\spring\slides.pdf",
                r"C:\talks\autumn\slides.pdf",
                "gamma/slides.pdf",
            ],
            40,
        );
        assert_eq!(ordinary_same_name, vec![r"…\spring", r"…\autumn", "gamma"]);

        // 4. Distinct filenames, root-only files, and bare filenames.
        let distinct = distinguishing_parent_labels(
            &[
                r"D:\Archive\talk-a.pdf",
                "/talks/demo/talk-b.pdf",
                "unknown.pdf",
                "/root-only.pdf",
                r"C:\drive-only.pdf",
            ],
            40,
        );
        assert_eq!(distinct, vec![r"D:\Archive", "…/demo", "", "/", r"C:\"]);

        // 5. Path where one parent chain is a suffix of another, plus drive-differing paths.
        let suffix_contained =
            distinguishing_parent_labels(&["/a/out/slides.pdf", "/x/a/out/slides.pdf"], 40);
        assert_eq!(suffix_contained, vec!["/a/out", "/x/a/out"]);
        let drive_diff = distinguishing_parent_labels(
            &[r"C:\slides\out\deck.pdf", r"D:\slides\out\deck.pdf"],
            40,
        );
        assert_eq!(drive_diff, vec![r"C:\slides\out", r"D:\slides\out"]);

        // 6. Deep identical tail + long common prefix: wide shows full suffix, narrow collapses middle.
        let deep_paths = [
            "/very/deep/shared/workspace/alpha/2026/spring/exports/out/slides.pdf",
            "/very/deep/shared/workspace/beta/2026/spring/exports/out/slides.pdf",
        ];
        assert_eq!(
            distinguishing_parent_labels(&deep_paths, 44),
            vec![
                "…/alpha/2026/spring/exports/out",
                "…/beta/2026/spring/exports/out",
            ]
        );
        assert_eq!(
            distinguishing_parent_labels(&deep_paths, 20),
            vec!["…/alpha/…/out", "…/beta/…/out"]
        );

        // 7. Narrow-window truncation preserves distinguishing ancestor AND leaf directory.
        let narrow_long = distinguishing_parent_labels(
            &[
                "/shared/very-long-project-alpha/out/slides.pdf",
                "/shared/very-long-project-beta/out/slides.pdf",
            ],
            22,
        );
        assert_ne!(narrow_long[0], narrow_long[1]);
        assert!(narrow_long[0].ends_with("/out") && narrow_long[0].contains("alpha"));
        assert!(narrow_long[1].ends_with("/out") && narrow_long[1].contains("beta"));
        assert!(str_display_cols(&narrow_long[0]) <= 22);
        assert!(str_display_cols(&narrow_long[1]) <= 22);

        // 8. UNC paths and cross-platform filename extraction.
        let unc = distinguishing_parent_labels(
            &[
                r"\\fileserver\decks\team-a\out\slides.pdf",
                r"\\fileserver\decks\team-b\out\slides.pdf",
            ],
            40,
        );
        assert_eq!(unc, vec![r"…\team-a\out", r"…\team-b\out"]);
        assert_eq!(
            recent_filename(r"C:\work\client-a\build\deck.pdf"),
            "deck.pdf"
        );
        assert_eq!(
            recent_filename("/talks/project-a/build/slides.pdf"),
            "slides.pdf"
        );
    }
}
