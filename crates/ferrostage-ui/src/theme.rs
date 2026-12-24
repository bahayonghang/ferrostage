//! The single presenter theme foundation from root DESIGN.md (`style:native-glass`, `terracotta`).
//! Never used by AudienceView.
use ferrostage_settings::Theme;

/// 4px semantic spacing scale (`DESIGN.md` spacing tokens).
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 24.0;
pub const SPACE_XXL: f32 = 32.0;

pub const CONTROL: f32 = 44.0;
pub const FOCUS_WIDTH: f32 = 2.0;
pub const FOCUS_GAP: f32 = 2.0;

/// Desktop corner radius ladder (`DESIGN.md` rounded tokens).
/// Micro badges, checkboxes, and blank-screen swatches.
pub const CHECK_RADIUS: f32 = 4.0;
/// General buttons, segmented controls, inputs, and navigation rows.
pub const CONTROL_RADIUS: f32 = 6.0;
/// Panels, cards, and floating overlays.
pub const PANEL_RADIUS: f32 = 8.0;
/// Default interactive control radius alias (desktop 6px).
pub const RADIUS: f32 = CONTROL_RADIUS;
/// Recessed wells inside panels.
pub const WELL_RADIUS: f32 = CONTROL_RADIUS;
/// Non-interactive wall clock and presentation time surfaces.
pub const READOUT_RADIUS: f32 = CONTROL_RADIUS;
pub const READOUT_TOP_ALPHA: f32 = 0.40;
pub const READOUT_BASE_ALPHA: f32 = 0.12;
/// Explicit pill exceptions only: status badges (`stage-label`), status/indicator
/// dots, and the 3px left selection indicator bar.
pub const PILL_RADIUS: f32 = 999.0;
pub const SPACING: f32 = SPACE_LG;

pub const SESSION_CONTROL: f32 = CONTROL;
pub const SESSION_ICON: f32 = 20.;
/// Minimum single-line Start button width at default text size.
pub const START_WIDTH: f32 = 136.;
pub const SESSION_WIDTH: f32 = 208.;
/// Minimum Restart segment width beside Resume at default text size.
pub const RESTART_WIDTH: f32 = 144.;

#[cfg(target_os = "windows")]
pub const DEFAULT_SANS_CANDIDATES: &[&str] = &[
    "Segoe UI Variable Text",
    "Segoe UI Variable Display",
    "Segoe UI",
    "Microsoft YaHei UI",
];

#[cfg(target_os = "macos")]
pub const DEFAULT_SANS_CANDIDATES: &[&str] = &["SF Pro Text", "SF Pro Display", "PingFang SC"];

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub const DEFAULT_SANS_CANDIDATES: &[&str] = &[
    "Noto Sans",
    "Noto Sans CJK SC",
    "Ubuntu",
    "Cantarell",
    "PingFang SC",
    "Microsoft YaHei UI",
];

pub(crate) const SYSTEM_SANS: &str = ".SystemUIFont";
pub const SETTINGS_WIDTH: f32 = 960.;
pub const SETTINGS_ROW: f32 = 56.;
pub const DISPLAY_PREVIEW_WIDTH: f32 = 420.;
pub const DISPLAY_PREVIEW_HEIGHT: f32 = 240.;
/// Integrated window titlebar height and caption control button width.
pub const TITLEBAR_HEIGHT: f32 = 32.0;
pub const TITLEBAR_BUTTON_WIDTH: f32 = 46.0;
/// Leading clearance and coordinates for macOS native traffic lights.
pub const MACOS_TRAFFIC_LIGHT_INSET: f32 = 78.0;
pub const MACOS_TRAFFIC_LIGHT_X: f32 = 12.0;
pub const MACOS_TRAFFIC_LIGHT_Y: f32 = 10.0;

/// Resolved presenter typography. Requested preferences remain in Settings.
#[derive(Clone, Debug)]
pub struct Typography {
    pub family: String,
    pub missing: bool,
    scale: f32,
}

impl Typography {
    pub fn resolve(settings: &ferrostage_settings::GeneralSettings, available: &[String]) -> Self {
        Self::resolve_with_candidates(settings, available, DEFAULT_SANS_CANDIDATES)
    }

    pub fn resolve_with_candidates(
        settings: &ferrostage_settings::GeneralSettings,
        available: &[String],
        candidates: &[&str],
    ) -> Self {
        let requested = settings.ui_font_family.trim();
        let installed = if requested.is_empty() {
            None
        } else {
            available
                .iter()
                .find(|name| name.eq_ignore_ascii_case(requested))
        };
        // Select an installed modern OS sans face before falling back to GPUI's
        // `.SystemUIFont` so DirectWrite never refreshes the system font collection
        // for an absent primary family during paint.
        let family = installed.map(String::as_str).unwrap_or_else(|| {
            candidates
                .iter()
                .find_map(|candidate| {
                    available
                        .iter()
                        .find(|name| name.eq_ignore_ascii_case(candidate))
                        .map(String::as_str)
                })
                .unwrap_or(SYSTEM_SANS)
        });
        Self {
            family: family.into(),
            missing: !requested.is_empty() && installed.is_none(),
            scale: settings.ui_font_size as f32 / 16.,
        }
    }

    pub fn size(&self, role: f32) -> f32 {
        role * self.scale
    }

    #[cfg(feature = "gpui")]
    pub fn font(&self) -> gpui::Font {
        static FALLBACKS: std::sync::LazyLock<gpui::FontFallbacks> =
            std::sync::LazyLock::new(|| {
                #[cfg(target_os = "windows")]
                let list = vec![
                    "Segoe UI Variable Text".into(),
                    "Segoe UI".into(),
                    "Microsoft YaHei UI".into(),
                    "PingFang SC".into(),
                    "Noto Sans SC".into(),
                    "Segoe UI Symbol".into(),
                ];
                #[cfg(target_os = "macos")]
                let list = vec![
                    "SF Pro Text".into(),
                    "PingFang SC".into(),
                    "Hiragino Sans GB".into(),
                    "Noto Sans SC".into(),
                ];
                #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                let list = vec![
                    "Noto Sans CJK SC".into(),
                    "PingFang SC".into(),
                    "Noto Sans SC".into(),
                    "Microsoft YaHei UI".into(),
                ];
                gpui::FontFallbacks::from_fonts(list)
            });
        gpui::Font {
            fallbacks: Some(FALLBACKS.clone()),
            ..gpui::font(self.family.clone())
        }
    }

    #[cfg(feature = "gpui")]
    pub fn numeric_font(&self) -> gpui::Font {
        static FEATURES: std::sync::LazyLock<gpui::FontFeatures> = std::sync::LazyLock::new(|| {
            gpui::FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
        });
        gpui::Font {
            features: FEATURES.clone(),
            ..self.font()
        }
    }
}

/// Translucent color token (`0xRRGGBB` + `alpha`). Keeps fill and alpha paired so
/// compositing and GPUI color conversion cannot drift apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    pub rgb: u32,
    pub alpha: f32,
}

impl Tint {
    pub const TRANSPARENT: Self = Self {
        rgb: 0x000000,
        alpha: 0.0,
    };

    pub const fn new(rgb: u32, alpha: f32) -> Self {
        Self { rgb, alpha }
    }

    pub const fn opaque(rgb: u32) -> Self {
        Self { rgb, alpha: 1.0 }
    }

    pub const fn composite_over(self, back: u32) -> u32 {
        if self.alpha <= 0.0 {
            back
        } else if self.alpha >= 1.0 {
            self.rgb
        } else {
            over(self.rgb, back, self.alpha)
        }
    }

    pub const fn resolve(self, base: u32, glass: bool) -> Self {
        if glass {
            self
        } else {
            Self::opaque(self.composite_over(base))
        }
    }

    #[cfg(feature = "gpui")]
    pub fn color(self) -> gpui::Rgba {
        gpui::rgb(self.rgb).alpha(self.alpha)
    }
}

/// Presenter colors following Design Atlas `style:native-glass` (`terracotta`).
///
/// Six palette groups are exposed:
/// - Translucent-reference: [`LIGHT`] (over `#F3F3F3`) and [`DARK`] (over `#202020`).
/// - OLED Pure Black: [`OLED`] (over `#000000`, every drawn surface `alpha == 1.0`).
/// - Solid Fallback (`alpha == 1.0`): [`LIGHT_OPAQUE`], [`DARK_OPAQUE`], and [`OLED_OPAQUE`]
///   (also reachable via [`Palette::opaque`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    // --- 17 canonical `style:native-glass` roles ---
    /// Opaque reference ground / Solid Fallback window fill (`#F3F3F3` / `#202020` / `#000000`).
    pub window_bg: u32,
    /// Primary scrollable canvas / panel Surface Wash (`content-bg`).
    pub content_bg: Tint,
    /// Tiles and recessed secondary surfaces (`tile-bg`).
    pub tile_bg: Tint,
    /// Elevated cards and setting surfaces (`card-bg`).
    pub card_bg: Tint,
    /// Transparent chrome strip wash (`bar-bg`).
    pub bar_bg: Tint,
    /// Neutral pointer hover wash (`hover`).
    pub hover: Tint,
    /// Neutral pointer pressed wash (`pressed`).
    pub pressed: Tint,
    /// Selected row / entry accent tint (`selection`).
    pub selection: Tint,
    /// Decorative 1px card/panel hairline (`border`, exempt from 3:1).
    pub border: Tint,
    /// Decorative 1px section/list separator (`divider`, exempt from 3:1).
    pub divider: Tint,
    /// Enabled control boundary (`control-edge`, gated >= 3.0:1). Never substitute `border`/`divider`.
    pub control_edge: Tint,
    /// Primary text and primary monochrome icons (`ink`).
    pub ink: u32,
    /// Secondary labels and metadata (`muted`).
    pub muted: u32,
    /// Primary action fill, focus ring, and 3px left selection bar (`accent`).
    pub accent: u32,
    /// Accent text and inline links (`accent-text`, gated >= 4.5:1).
    pub accent_text: u32,
    /// Foreground over `accent` fills (`on-accent`, gated >= 4.5:1).
    pub on_accent: u32,
    /// Destructive / error ink (`danger`, also aliased as `error`).
    pub danger: u32,

    // --- Presenter-mapped surface & semantic roles ---
    /// L1 panel wash (maps to `content_bg`).
    pub sheet: Tint,
    /// Pre-composited opaque L1 panel surface (`alpha == 1.0`).
    pub sheet_solid: u32,
    /// L1 panel 1px decorative edge (maps to `border`).
    pub sheet_edge: Tint,
    /// L2 floating overlay fill (always opaque `alpha == 1.0`).
    pub overlay: Tint,
    /// Opaque L2 floating overlay color (`alpha == 1.0`).
    pub overlay_solid: u32,
    /// Opaque 1px L2 overlay edge (`alpha == 1.0`).
    pub overlay_edge: Tint,
    /// Recessed inset well inside a panel (inputs, notes, previews).
    pub well: Tint,
    /// Neutral secondary button and segmented control track fill.
    pub control: Tint,
    pub control_hover: Tint,
    pub control_pressed: Tint,
    /// Selected option lifted off a segmented `control` track.
    pub segment: u32,
    /// Inline raised item / diagram surface (`alpha == 1.0`).
    pub raised: u32,
    /// Decorative separator alias (maps to `divider`).
    pub hairline: Tint,
    /// Body text and neutral button labels.
    pub body: u32,
    /// Primary action hover/pressed fills.
    pub accent_hover: u32,
    pub accent_pressed: u32,
    /// Focus ring and selection indicator color (maps to `accent`).
    pub focus: u32,
    /// Pre-composited opaque selected row / badge wash.
    pub accent_wash: u32,
    /// Status text and status mark colors only.
    pub success: u32,
    pub warning: u32,
    pub error: u32,
    pub error_wash: u32,
    /// Integrated titlebar text, icons, and hover/pressed control fills.
    pub titlebar_ink: u32,
    pub titlebar_inactive_ink: u32,
    pub titlebar_icon: u32,
    pub titlebar_inactive_icon: u32,
    pub titlebar_control_hover: Tint,
    pub titlebar_control_pressed: Tint,
    /// Exclusive danger-red hover/pressed fills and icon foreground for the titlebar close button.
    pub titlebar_close_hover: u32,
    pub titlebar_close_pressed: u32,
    pub titlebar_on_close: u32,
    pub is_dark: bool,
    pub is_oled: bool,
    pub is_opaque: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Navigation,
    Black,
    White,
    Tool,
    Destructive,
    Utility,
    /// One option of a segmented control; the track is `control`.
    Segment,
    /// The session Stop action: error text on its own wash.
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonStyle {
    pub fill: Tint,
    pub ink: u32,
    pub hover: Tint,
    pub pressed: Tint,
    pub radius: f32,
    /// Non-color selected-state mark, drawn in a fixed slot.
    pub indicator: Option<u32>,
}

impl Palette {
    /// Pre-composites every translucent Surface Wash and control tint onto its locked
    /// reference background so every drawn surface has `alpha == 1.0`.
    pub const fn opaque(self) -> Self {
        let base = self.window_bg;
        let sheet_solid = self.content_bg.composite_over(base);
        let content_bg = Tint::opaque(sheet_solid);
        let tile_bg = Tint::opaque(self.tile_bg.composite_over(base));
        let card_bg = Tint::opaque(self.card_bg.composite_over(base));
        let bar_bg = Tint::opaque(self.bar_bg.composite_over(base));
        let hover = Tint::opaque(self.hover.composite_over(base));
        let pressed = Tint::opaque(self.pressed.composite_over(base));
        let selection = Tint::opaque(self.selection.composite_over(sheet_solid));
        let border = Tint::opaque(self.border.composite_over(base));
        let divider = Tint::opaque(self.divider.composite_over(base));
        let control_edge = Tint::opaque(self.control_edge.composite_over(base));
        let well = Tint::opaque(self.well.composite_over(sheet_solid));
        let control = Tint::opaque(self.control.composite_over(sheet_solid));
        let control_hover = Tint::opaque(self.control_hover.composite_over(sheet_solid));
        let control_pressed = Tint::opaque(self.control_pressed.composite_over(sheet_solid));
        let titlebar_control_hover = Tint::opaque(self.titlebar_control_hover.composite_over(base));
        let titlebar_control_pressed =
            Tint::opaque(self.titlebar_control_pressed.composite_over(base));

        Self {
            content_bg,
            tile_bg,
            card_bg,
            bar_bg,
            hover,
            pressed,
            selection,
            border,
            divider,
            control_edge,
            sheet: content_bg,
            sheet_solid,
            sheet_edge: border,
            overlay: Tint::opaque(self.overlay_solid),
            overlay_edge: Tint::opaque(self.overlay_edge.composite_over(self.overlay_solid)),
            well,
            control,
            control_hover,
            control_pressed,
            hairline: divider,
            titlebar_control_hover,
            titlebar_control_pressed,
            is_opaque: true,
            ..self
        }
    }

    pub fn button(
        self,
        kind: ButtonKind,
        enabled: bool,
        selected: bool,
        glass: bool,
    ) -> ButtonStyle {
        let effective_glass = glass && !self.is_opaque;
        let is_segmented = matches!(
            kind,
            ButtonKind::Segment | ButtonKind::Black | ButtonKind::White | ButtonKind::Tool
        );
        let mut style = ButtonStyle {
            fill: if is_segmented && !selected {
                Tint::TRANSPARENT
            } else {
                self.control.resolve(self.sheet_solid, effective_glass)
            },
            ink: self.body,
            hover: self
                .control_hover
                .resolve(self.sheet_solid, effective_glass),
            pressed: self
                .control_pressed
                .resolve(self.sheet_solid, effective_glass),
            radius: CONTROL_RADIUS,
            indicator: None,
        };
        match kind {
            ButtonKind::Primary => {
                style.fill = Tint::opaque(self.accent);
                style.ink = self.on_accent;
                style.hover = Tint::opaque(self.accent_hover);
                style.pressed = Tint::opaque(self.accent_pressed);
                style.indicator = selected.then_some(self.on_accent);
            }
            ButtonKind::Stop => {
                style.fill = Tint::opaque(self.error_wash);
                style.ink = self.error;
                style.hover = Tint::opaque(over(self.ink, self.error_wash, 0.03));
                style.pressed = Tint::opaque(over(self.ink, self.error_wash, 0.06));
                style.indicator = selected.then_some(self.focus);
            }
            ButtonKind::Destructive => {
                style.ink = self.error;
                style.indicator = selected.then_some(self.focus);
            }
            // Black/white cover and drawing tools are options of segmented groups.
            ButtonKind::Segment | ButtonKind::Black | ButtonKind::White | ButtonKind::Tool
                if selected =>
            {
                style.fill = Tint::opaque(self.segment);
                style.ink = self.ink;
                style.hover = Tint::opaque(over(self.ink, self.segment, 0.03));
                style.pressed = Tint::opaque(over(self.ink, self.segment, 0.06));
                style.indicator = Some(self.focus);
            }
            _ if selected => {
                style.fill = Tint::opaque(self.accent_wash);
                style.ink = self.ink;
                style.indicator = Some(self.focus);
            }
            _ => {}
        }
        if !enabled {
            style.fill = if is_segmented {
                Tint::TRANSPARENT
            } else {
                self.control.resolve(self.sheet_solid, effective_glass)
            };
            style.ink = self.muted;
            style.indicator = selected.then_some(self.muted);
        }
        style
    }
}

/// Source-over composition of opaque `front` at `alpha` on opaque `back`.
pub const fn over(front: u32, back: u32, alpha: f32) -> u32 {
    let mut rgb = 0u32;
    let shifts = [16u32, 8u32, 0u32];
    let mut i = 0;
    while i < 3 {
        let shift = shifts[i];
        let a = ((front >> shift) & 255) as f32;
        let b = ((back >> shift) & 255) as f32;
        let blended = a * alpha + b * (1.0 - alpha);
        let rounded = (blended + 0.5) as u32;
        let clamped = if rounded > 255 { 255 } else { rounded };
        rgb |= clamped << shift;
        i += 1;
    }
    rgb
}

/// Light translucent-reference palette (`style:native-glass`, `terracotta`, over `#F3F3F3`).
pub const LIGHT: Palette = Palette {
    window_bg: 0xF3F3F3,
    content_bg: Tint::new(0xFFFFFF, 0.50),
    tile_bg: Tint::new(0xFFFFFF, 0.65),
    card_bg: Tint::new(0xFFFFFF, 0.75),
    bar_bg: Tint::new(0xFFFFFF, 0.70),
    hover: Tint::new(0x000000, 0.04),
    pressed: Tint::new(0x000000, 0.08),
    selection: Tint::new(0x9E3E14, 0.12),
    border: Tint::new(0x000000, 0.08),
    divider: Tint::new(0x000000, 0.06),
    control_edge: Tint::new(0x000000, 0.52),
    ink: 0x1A1A1A,
    muted: 0x595959,
    accent: 0x9E3E14,
    accent_text: 0x8C3510,
    on_accent: 0xFFFFFF,
    danger: 0xB91C1C,
    sheet: Tint::new(0xFFFFFF, 0.50),
    sheet_solid: 0xF9F9F9,
    sheet_edge: Tint::new(0x000000, 0.08),
    overlay: Tint::opaque(0xFFFFFF),
    overlay_solid: 0xFFFFFF,
    overlay_edge: Tint::opaque(0xD6D6D6),
    well: Tint::new(0x000000, 0.04),
    control: Tint::new(0x000000, 0.05),
    control_hover: Tint::new(0x000000, 0.075),
    control_pressed: Tint::new(0x000000, 0.10),
    segment: 0xFFFFFF,
    raised: 0xFFFFFF,
    hairline: Tint::new(0x000000, 0.06),
    body: 0x2B2B2B,
    accent_hover: 0xB3481A,
    accent_pressed: 0x87330F,
    focus: 0x9E3E14,
    accent_wash: 0xEEE3DE,
    success: 0x166534,
    warning: 0x7C4A03,
    error: 0xB91C1C,
    error_wash: 0xFCE8E8,
    titlebar_ink: 0x1A1A1A,
    titlebar_inactive_ink: 0x595959,
    titlebar_icon: 0x1A1A1A,
    titlebar_inactive_icon: 0x595959,
    titlebar_control_hover: Tint::new(0x000000, 0.04),
    titlebar_control_pressed: Tint::new(0x000000, 0.08),
    titlebar_close_hover: 0xC42B1C,
    titlebar_close_pressed: 0xA62317,
    titlebar_on_close: 0xFFFFFF,
    is_dark: false,
    is_oled: false,
    is_opaque: false,
};

/// Dark translucent-reference palette (`style:native-glass`, `terracotta`, over `#202020`).
pub const DARK: Palette = Palette {
    window_bg: 0x202020,
    content_bg: Tint::new(0xFFFFFF, 0.04),
    tile_bg: Tint::new(0xFFFFFF, 0.06),
    card_bg: Tint::new(0xFFFFFF, 0.07),
    bar_bg: Tint::new(0x262626, 0.70),
    hover: Tint::new(0xFFFFFF, 0.08),
    pressed: Tint::new(0xFFFFFF, 0.05),
    selection: Tint::new(0xF2A072, 0.18),
    border: Tint::new(0xFFFFFF, 0.09),
    divider: Tint::new(0xFFFFFF, 0.07),
    control_edge: Tint::new(0xFFFFFF, 0.55),
    ink: 0xF3F3F3,
    muted: 0xB4B4B4,
    accent: 0xF2A072,
    accent_text: 0xF6B089,
    on_accent: 0x101418,
    danger: 0xFF99A4,
    sheet: Tint::new(0xFFFFFF, 0.04),
    sheet_solid: 0x292929,
    sheet_edge: Tint::new(0xFFFFFF, 0.09),
    overlay: Tint::opaque(0x2C2C2C),
    overlay_solid: 0x2C2C2C,
    overlay_edge: Tint::opaque(0x3D3D3D),
    well: Tint::new(0x000000, 0.20),
    control: Tint::new(0xFFFFFF, 0.06),
    control_hover: Tint::new(0xFFFFFF, 0.08),
    control_pressed: Tint::new(0xFFFFFF, 0.05),
    segment: 0x4A4A4A,
    raised: 0x303030,
    hairline: Tint::new(0xFFFFFF, 0.07),
    body: 0xE6E6E6,
    accent_hover: 0xF6B089,
    accent_pressed: 0xE58F5E,
    focus: 0xF2A072,
    accent_wash: 0x4D3E36,
    success: 0x7AD99E,
    warning: 0xF0C06E,
    error: 0xFF99A4,
    error_wash: 0x3B2326,
    titlebar_ink: 0xF3F3F3,
    titlebar_inactive_ink: 0x9E9E9E,
    titlebar_icon: 0xF3F3F3,
    titlebar_inactive_icon: 0x9E9E9E,
    titlebar_control_hover: Tint::new(0xFFFFFF, 0.08),
    titlebar_control_pressed: Tint::new(0xFFFFFF, 0.05),
    titlebar_close_hover: 0xC42B1C,
    titlebar_close_pressed: 0xA62317,
    titlebar_on_close: 0xFFFFFF,
    is_dark: true,
    is_oled: false,
    is_opaque: false,
};

/// OLED Pure Black palette (`style:native-glass`, `terracotta`, `#000000`, `alpha == 1.0`).
pub const OLED: Palette = Palette {
    window_bg: 0x000000,
    content_bg: Tint::opaque(0x0B0B0B),
    tile_bg: Tint::opaque(0x121212),
    card_bg: Tint::opaque(0x161616),
    bar_bg: Tint::opaque(0x0A0A0A),
    hover: Tint::opaque(0x1E1E1E),
    pressed: Tint::opaque(0x141414),
    selection: Tint::opaque(0x35261E),
    border: Tint::opaque(0x262626),
    divider: Tint::opaque(0x1F1F1F),
    control_edge: Tint::opaque(0x8A8A8A),
    ink: 0xF5F5F5,
    muted: 0xADADAD,
    accent: 0xF2A072,
    accent_text: 0xF6B089,
    on_accent: 0x101418,
    danger: 0xFF99A4,
    sheet: Tint::opaque(0x0B0B0B),
    sheet_solid: 0x0B0B0B,
    sheet_edge: Tint::opaque(0x262626),
    overlay: Tint::opaque(0x161616),
    overlay_solid: 0x161616,
    overlay_edge: Tint::opaque(0x2E2E2E),
    well: Tint::opaque(0x060606),
    control: Tint::opaque(0x121212),
    control_hover: Tint::opaque(0x1E1E1E),
    control_pressed: Tint::opaque(0x262626),
    segment: 0x2E2E2E,
    raised: 0x161616,
    hairline: Tint::opaque(0x1F1F1F),
    body: 0xE8E8E8,
    accent_hover: 0xF6B089,
    accent_pressed: 0xE58F5E,
    focus: 0xF2A072,
    accent_wash: 0x35261E,
    success: 0x7AD99E,
    warning: 0xF0C06E,
    error: 0xFF99A4,
    error_wash: 0x2B1619,
    titlebar_ink: 0xF5F5F5,
    titlebar_inactive_ink: 0x9A9A9A,
    titlebar_icon: 0xF5F5F5,
    titlebar_inactive_icon: 0x9A9A9A,
    titlebar_control_hover: Tint::opaque(0x1E1E1E),
    titlebar_control_pressed: Tint::opaque(0x141414),
    titlebar_close_hover: 0xC42B1C,
    titlebar_close_pressed: 0xA62317,
    titlebar_on_close: 0xFFFFFF,
    is_dark: true,
    is_oled: true,
    is_opaque: true,
};

/// Pre-composited opaque Solid Fallback groups (`alpha == 1.0`).
pub const LIGHT_OPAQUE: Palette = LIGHT.opaque();
pub const DARK_OPAQUE: Palette = DARK.opaque();
pub const OLED_OPAQUE: Palette = OLED.opaque();

pub const ALL_PALETTES: [(&str, Palette); 6] = [
    ("light", LIGHT),
    ("dark", DARK),
    ("oled", OLED),
    ("light-opaque", LIGHT_OPAQUE),
    ("dark-opaque", DARK_OPAQUE),
    ("oled-opaque", OLED_OPAQUE),
];

pub fn palette(theme: Theme, system_dark: bool) -> Palette {
    match theme {
        Theme::Black => OLED,
        Theme::Dark => DARK,
        Theme::Light => LIGHT,
        Theme::System if system_dark => DARK,
        Theme::System => LIGHT,
    }
}

/// Resolve the active palette for either translucent OS backdrop (`opaque == false`)
/// or pre-composited Solid Fallback / OLED Pure Black (`opaque == true`).
pub fn palette_for_surface(theme: Theme, system_dark: bool, opaque: bool) -> Palette {
    let base = palette(theme, system_dark);
    if opaque { base.opaque() } else { base }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typography_resolves_modern_sans_defaults_and_preserves_custom_override() {
        let mut general = ferrostage_settings::GeneralSettings {
            ui_font_family: "missing family".into(),
            ui_font_size: 24,
            ..Default::default()
        };
        let available = vec!["Installed Family".into()];
        let fallback = Typography::resolve(&general, &available);
        assert!(fallback.missing);
        assert_eq!(fallback.family, SYSTEM_SANS);
        assert_eq!(fallback.size(20.), 30.);
        assert_eq!(general.ui_font_family, "missing family");

        general.ui_font_family = "installed family".into();
        let installed = Typography::resolve(&general, &available);
        assert!(!installed.missing);
        assert_eq!(installed.family, "Installed Family");

        // Modern Windows & macOS system sans chains prioritize variable faces first.
        let win_candidates = &[
            "Segoe UI Variable Text",
            "Segoe UI Variable Display",
            "Segoe UI",
            "Microsoft YaHei UI",
        ];
        let with_win_modern = vec![
            "Arial".into(),
            "Microsoft YaHei UI".into(),
            "Segoe UI".into(),
            "Segoe UI Variable Text".into(),
        ];
        general.ui_font_family.clear();
        let win_default =
            Typography::resolve_with_candidates(&general, &with_win_modern, win_candidates);
        assert!(!win_default.missing);
        assert_eq!(win_default.family, "Segoe UI Variable Text");

        // Custom user override still wins over modern system defaults.
        general.ui_font_family = "Arial".into();
        assert_eq!(
            Typography::resolve_with_candidates(&general, &with_win_modern, win_candidates).family,
            "Arial"
        );

        // Missing custom font falls back to the preferred modern sans face and flags missing.
        general.ui_font_family = "missing family".into();
        let win_missing =
            Typography::resolve_with_candidates(&general, &with_win_modern, win_candidates);
        assert!(win_missing.missing);
        assert_eq!(win_missing.family, "Segoe UI Variable Text");

        // macOS candidate priority selects SF Pro Text ahead of PingFang SC.
        let mac_candidates = &["SF Pro Text", "SF Pro Display", "PingFang SC"];
        let with_mac_modern = vec!["PingFang SC".into(), "SF Pro Text".into()];
        general.ui_font_family.clear();
        assert_eq!(
            Typography::resolve_with_candidates(&general, &with_mac_modern, mac_candidates).family,
            "SF Pro Text"
        );
    }

    fn luminance(color: u32) -> f64 {
        let channels = [color >> 16, color >> 8, color].map(|v| {
            let c = f64::from(v & 255) / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722
    }

    fn contrast(a: u32, b: u32) -> f64 {
        let a = luminance(a);
        let b = luminance(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    const KINDS: [ButtonKind; 9] = [
        ButtonKind::Primary,
        ButtonKind::Navigation,
        ButtonKind::Black,
        ButtonKind::White,
        ButtonKind::Tool,
        ButtonKind::Destructive,
        ButtonKind::Utility,
        ButtonKind::Segment,
        ButtonKind::Stop,
    ];

    /// Locked `style:native-glass` reference composition chain for a palette:
    /// `window_bg` (`#F3F3F3` / `#202020` / `#000000`) -> Surface Washes -> interactive layers.
    fn canonical_surfaces(p: Palette) -> Vec<(&'static str, u32)> {
        let base = p.window_bg;
        let content = p.content_bg.composite_over(base);
        vec![
            ("window-bg", base),
            ("content-bg", content),
            ("tile-bg", p.tile_bg.composite_over(base)),
            ("card-bg", p.card_bg.composite_over(base)),
            ("bar-bg", p.bar_bg.composite_over(base)),
            ("hover", p.hover.composite_over(base)),
            ("pressed", p.pressed.composite_over(base)),
            ("selection", p.selection.composite_over(content)),
        ]
    }

    fn panel_and_overlay_surfaces(p: Palette) -> Vec<u32> {
        let sheet_ref = p.sheet.composite_over(p.window_bg);
        vec![
            p.sheet_solid,
            sheet_ref,
            p.overlay_solid,
            p.overlay.composite_over(p.window_bg),
            p.raised,
        ]
    }

    #[test]
    fn desktop_spacing_and_radius_ladder_follow_4px_grid() {
        for space in [SPACE_XS, SPACE_SM, SPACE_MD, SPACE_LG, SPACE_XL, SPACE_XXL] {
            assert_eq!(space % 4.0, 0.0, "spacing {space} must sit on 4px grid");
        }
        assert_eq!(
            [SPACE_XS, SPACE_SM, SPACE_MD, SPACE_LG, SPACE_XL, SPACE_XXL],
            [4.0, 8.0, 12.0, 16.0, 24.0, 32.0]
        );
        assert_eq!(CHECK_RADIUS, 4.0);
        assert_eq!(CONTROL_RADIUS, 6.0);
        assert_eq!(PANEL_RADIUS, 8.0);
        assert_eq!(RADIUS, CONTROL_RADIUS);
        assert_eq!(WELL_RADIUS, CONTROL_RADIUS);
        assert_eq!(READOUT_RADIUS, CONTROL_RADIUS);
        assert_eq!(PILL_RADIUS, 999.0);
    }

    #[test]
    fn all_six_native_glass_groups_match_terracotta_contract_and_alpha_boundaries() {
        // Locked reference window backgrounds.
        assert_eq!(LIGHT.window_bg, 0xF3F3F3);
        assert_eq!(DARK.window_bg, 0x202020);
        assert_eq!(OLED.window_bg, 0x000000);

        // Translucent-reference groups preserve Surface Wash translucency, while L2 overlay stays opaque.
        for (name, p) in [("light", LIGHT), ("dark", DARK)] {
            assert!(!p.is_opaque, "{name} is translucent-reference");
            assert!(p.content_bg.alpha > 0.0 && p.content_bg.alpha < 1.0);
            assert!(p.tile_bg.alpha > 0.0 && p.tile_bg.alpha < 1.0);
            assert!(p.card_bg.alpha > 0.0 && p.card_bg.alpha < 1.0);
            assert!(p.bar_bg.alpha > 0.0 && p.bar_bg.alpha < 1.0);
            assert!(p.control_edge.alpha > 0.0 && p.control_edge.alpha < 1.0);
            assert_eq!(p.overlay.alpha, 1.0, "{name} L2 overlay must be opaque");
            assert_eq!(
                p.overlay_edge.alpha, 1.0,
                "{name} L2 overlay edge must be opaque"
            );
        }

        // Exact pre-composited terracotta opaque fallback values from `design_catalog.py palette`.
        assert_eq!(LIGHT_OPAQUE.content_bg, Tint::opaque(0xF9F9F9));
        assert_eq!(LIGHT_OPAQUE.tile_bg, Tint::opaque(0xFBFBFB));
        assert_eq!(LIGHT_OPAQUE.card_bg, Tint::opaque(0xFCFCFC));
        assert_eq!(LIGHT_OPAQUE.bar_bg, Tint::opaque(0xFBFBFB));
        assert_eq!(LIGHT_OPAQUE.hover, Tint::opaque(0xE9E9E9));
        assert_eq!(LIGHT_OPAQUE.pressed, Tint::opaque(0xE0E0E0));
        assert_eq!(LIGHT_OPAQUE.selection, Tint::opaque(0xEEE3DE));
        assert_eq!(LIGHT_OPAQUE.border, Tint::opaque(0xE0E0E0));
        assert_eq!(LIGHT_OPAQUE.divider, Tint::opaque(0xE4E4E4));
        assert_eq!(LIGHT_OPAQUE.control_edge, Tint::opaque(0x757575));

        assert_eq!(DARK_OPAQUE.content_bg, Tint::opaque(0x292929));
        assert_eq!(DARK_OPAQUE.tile_bg, Tint::opaque(0x2D2D2D));
        assert_eq!(DARK_OPAQUE.card_bg, Tint::opaque(0x303030));
        assert_eq!(DARK_OPAQUE.bar_bg, Tint::opaque(0x242424));
        assert_eq!(DARK_OPAQUE.hover, Tint::opaque(0x323232));
        assert_eq!(DARK_OPAQUE.pressed, Tint::opaque(0x2B2B2B));
        assert_eq!(DARK_OPAQUE.selection, Tint::opaque(0x4D3E36));
        assert_eq!(DARK_OPAQUE.border, Tint::opaque(0x343434));
        assert_eq!(DARK_OPAQUE.divider, Tint::opaque(0x303030));
        assert_eq!(DARK_OPAQUE.control_edge, Tint::opaque(0x9B9B9B));

        assert_eq!(OLED, OLED_OPAQUE);

        // OLED and all three opaque fallback groups enforce `alpha == 1.0` on every drawn surface.
        for (name, p) in [
            ("oled", OLED),
            ("light-opaque", LIGHT_OPAQUE),
            ("dark-opaque", DARK_OPAQUE),
            ("oled-opaque", OLED_OPAQUE),
        ] {
            assert!(p.is_opaque, "{name} must mark is_opaque");
            for (role, tint) in [
                ("content_bg", p.content_bg),
                ("tile_bg", p.tile_bg),
                ("card_bg", p.card_bg),
                ("bar_bg", p.bar_bg),
                ("hover", p.hover),
                ("pressed", p.pressed),
                ("selection", p.selection),
                ("border", p.border),
                ("divider", p.divider),
                ("control_edge", p.control_edge),
                ("sheet", p.sheet),
                ("sheet_edge", p.sheet_edge),
                ("overlay", p.overlay),
                ("overlay_edge", p.overlay_edge),
                ("well", p.well),
                ("control", p.control),
                ("control_hover", p.control_hover),
                ("control_pressed", p.control_pressed),
                ("hairline", p.hairline),
                ("titlebar_control_hover", p.titlebar_control_hover),
                ("titlebar_control_pressed", p.titlebar_control_pressed),
            ] {
                assert_eq!(
                    tint.alpha, 1.0,
                    "{name}.{role} must have alpha == 1.0 in solid/OLED mode"
                );
            }
        }
    }

    #[test]
    fn button_defaults_to_desktop_6px_radius_and_segments_stay_transparent() {
        for (name, p) in ALL_PALETTES {
            for kind in KINDS {
                for enabled in [false, true] {
                    for selected in [false, true] {
                        for glass in [false, true] {
                            let style = p.button(kind, enabled, selected, glass);
                            assert_eq!(
                                style.radius, CONTROL_RADIUS,
                                "{name} {kind:?} must default to 6px desktop control radius"
                            );
                        }
                    }
                }
            }

            for kind in [
                ButtonKind::Navigation,
                ButtonKind::Utility,
                ButtonKind::Destructive,
            ] {
                let solid = p.button(kind, true, false, false);
                assert_eq!(
                    solid.fill,
                    Tint::opaque(p.control.composite_over(p.sheet_solid))
                );
                assert_eq!(
                    solid.hover,
                    Tint::opaque(p.control_hover.composite_over(p.sheet_solid))
                );
                assert_eq!(
                    solid.pressed,
                    Tint::opaque(p.control_pressed.composite_over(p.sheet_solid))
                );
            }

            for kind in [
                ButtonKind::Segment,
                ButtonKind::Black,
                ButtonKind::White,
                ButtonKind::Tool,
            ] {
                for glass in [false, true] {
                    for enabled in [false, true] {
                        let unselected = p.button(kind, enabled, false, glass);
                        assert_eq!(
                            unselected.fill,
                            Tint::TRANSPARENT,
                            "{name} {kind:?} unselected must stay Tint::TRANSPARENT"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn semantic_button_states_keep_text_focus_and_selection_readable_across_six_groups() {
        for (name, p) in ALL_PALETTES {
            let panel_surfaces = panel_and_overlay_surfaces(p);
            for kind in KINDS {
                let is_segmented = matches!(
                    kind,
                    ButtonKind::Segment | ButtonKind::Black | ButtonKind::White | ButtonKind::Tool
                );
                for enabled in [false, true] {
                    for selected in [false, true] {
                        for glass in [false, true] {
                            let style = p.button(kind, enabled, selected, glass);
                            for &sheet in &panel_surfaces {
                                let base = if is_segmented {
                                    p.control.composite_over(sheet)
                                } else {
                                    sheet
                                };
                                let fill_bg = style.fill.composite_over(base);
                                let hover_bg = style.hover.composite_over(base);
                                let pressed_bg = style.pressed.composite_over(base);
                                assert!(
                                    contrast(style.ink, fill_bg) >= 4.5,
                                    "{name} {kind:?} enabled={enabled} selected={selected} glass={glass} on {fill_bg:06x}"
                                );
                                if enabled {
                                    assert!(
                                        contrast(style.ink, hover_bg) >= 4.5,
                                        "{name} hover {kind:?} on {hover_bg:06x}"
                                    );
                                    assert!(
                                        contrast(style.ink, pressed_bg) >= 4.5,
                                        "{name} press {kind:?} on {pressed_bg:06x}"
                                    );
                                }
                                if kind != ButtonKind::Primary {
                                    assert!(
                                        contrast(p.focus, fill_bg) >= 3.0,
                                        "{name} focus {kind:?} on {fill_bg:06x}"
                                    );
                                }
                                assert_eq!(style.indicator.is_some(), selected, "{name} {kind:?}");
                                if let Some(mark) = style.indicator.filter(|_| enabled) {
                                    for bg in [fill_bg, hover_bg, pressed_bg] {
                                        assert!(
                                            contrast(mark, bg) >= 3.0,
                                            "{name} mark {kind:?} {bg:06x}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn terracotta_primary_action_pairs_white_on_light_and_dark_ink_on_dark_oled() {
        for p in [LIGHT, LIGHT_OPAQUE] {
            assert_eq!(p.accent, 0x9E3E14);
            assert_eq!(p.on_accent, 0xFFFFFF);
            for fill in [p.accent, p.accent_hover, p.accent_pressed] {
                assert!(
                    contrast(p.on_accent, fill) >= 4.5,
                    "light terracotta white-on-accent must meet >= 4.5:1 on {fill:06x}"
                );
            }
        }
        for p in [DARK, DARK_OPAQUE, OLED, OLED_OPAQUE] {
            assert_eq!(p.accent, 0xF2A072);
            assert_eq!(p.on_accent, 0x101418);
            for fill in [p.accent, p.accent_hover, p.accent_pressed] {
                assert!(
                    contrast(p.on_accent, fill) >= 4.5,
                    "dark/OLED terracotta on-accent must meet >= 4.5:1 on {fill:06x}"
                );
            }
        }
    }

    #[test]
    fn all_six_groups_meet_wcag_aa_contrast_and_separate_control_edge_from_hairlines() {
        for (name, p) in ALL_PALETTES {
            // Canonical 17-role contrast matrix on locked reference ground.
            for (surface_name, bg) in canonical_surfaces(p) {
                for (fg_name, fg) in [
                    ("ink", p.ink),
                    ("body", p.body),
                    ("muted", p.muted),
                    ("accent_text", p.accent_text),
                    ("success", p.success),
                    ("warning", p.warning),
                    ("danger", p.danger),
                ] {
                    assert!(
                        contrast(fg, bg) >= 4.5,
                        "{name} {fg_name} ({fg:06x}) on {surface_name} ({bg:06x}) = {:.2}",
                        contrast(fg, bg)
                    );
                }
                let edge_fg = p.control_edge.composite_over(bg);
                assert!(
                    contrast(edge_fg, bg) >= 3.0,
                    "{name} control_edge ({edge_fg:06x}) on {surface_name} ({bg:06x}) = {:.2}",
                    contrast(edge_fg, bg)
                );
                assert!(
                    contrast(p.focus, bg) >= 3.0,
                    "{name} focus ({:06x}) on {surface_name} ({bg:06x}) = {:.2}",
                    p.focus,
                    contrast(p.focus, bg)
                );
            }

            // Decorative `border` and `divider` stay subtle hairlines (< 3.0:1), distinct from `control_edge`.
            let border_on_base = p.border.composite_over(p.window_bg);
            let divider_on_base = p.divider.composite_over(p.window_bg);
            assert!(
                contrast(border_on_base, p.window_bg) < 3.0,
                "{name} decorative border must stay distinct from 3:1 control_edge"
            );
            assert!(
                contrast(divider_on_base, p.window_bg) < 3.0,
                "{name} decorative divider must stay distinct from 3:1 control_edge"
            );

            // Presenter panel, well, control, and overlay surfaces.
            let bases = panel_and_overlay_surfaces(p);
            for &base in &bases {
                let well = p.well.composite_over(base);
                let ctrl = p.control.composite_over(base);
                let hover = p.control_hover.composite_over(base);
                let pressed = p.control_pressed.composite_over(base);
                for surface in [base, well, ctrl, hover, pressed, p.accent_wash] {
                    for text in [
                        p.ink,
                        p.body,
                        p.muted,
                        p.accent_text,
                        p.success,
                        p.warning,
                        p.error,
                    ] {
                        assert!(
                            contrast(text, surface) >= 4.5,
                            "{name} {text:06x} on {surface:06x} = {:.2}",
                            contrast(text, surface)
                        );
                    }
                }
                let edge_on_base = p.control_edge.composite_over(base);
                let edge_on_well = p.control_edge.composite_over(well);
                assert!(contrast(edge_on_base, base) >= 3.0, "{name} edge/base");
                assert!(contrast(edge_on_well, well) >= 3.0, "{name} edge/well");
                assert!(contrast(p.focus, well) >= 3.0, "{name} focus/well");
                assert!(contrast(p.segment, ctrl) >= 1.1, "{name} segment lift");
            }
            assert!(contrast(p.error, p.error_wash) >= 4.5, "{name} error wash");
        }

        assert!(palette(Theme::System, true).is_dark);
        assert!(!palette(Theme::System, false).is_dark);
        assert_eq!(palette(Theme::System, true).sheet_solid, DARK.sheet_solid);
        assert_eq!(palette(Theme::System, false).sheet_solid, LIGHT.sheet_solid);
    }

    #[test]
    fn neutral_chrome_keeps_single_terracotta_accent_and_exclusive_close_red() {
        fn hue_saturation(color: u32) -> (f64, f64) {
            let [r, g, b] = [color >> 16, color >> 8, color].map(|v| f64::from(v & 255) / 255.);
            let (max, min) = (r.max(g).max(b), r.min(g).min(b));
            let delta = max - min;
            if delta == 0. {
                return (0., 0.);
            }
            let lightness = (max + min) / 2.;
            let saturation = delta / (1. - (2. * lightness - 1.).abs());
            let hue = if max == r {
                60. * ((g - b) / delta).rem_euclid(6.)
            } else if max == g {
                60. * ((b - r) / delta + 2.)
            } else {
                60. * ((r - g) / delta + 4.)
            };
            (hue, saturation)
        }

        for (name, p) in ALL_PALETTES {
            // Neutral surfaces and text remain achromatic (zero warm-brown cast competing with slides).
            for neutral in [
                p.window_bg,
                p.content_bg.rgb,
                p.tile_bg.rgb,
                p.card_bg.rgb,
                p.bar_bg.rgb,
                p.hover.rgb,
                p.pressed.rgb,
                p.border.rgb,
                p.divider.rgb,
                p.control_edge.rgb,
                p.overlay_solid,
                p.overlay_edge.rgb,
                p.well.rgb,
                p.control.rgb,
                p.raised,
                p.segment,
                p.ink,
                p.body,
                p.muted,
            ] {
                let (_, saturation) = hue_saturation(neutral);
                assert!(
                    saturation <= 0.05,
                    "{name} neutral surface {neutral:06x} must stay achromatic (sat={saturation:.2})"
                );
            }

            // Terracotta accent stays in warm orange-terracotta hue without green/purple chrome.
            for warm in [
                p.accent,
                p.accent_hover,
                p.accent_pressed,
                p.accent_text,
                p.focus,
                p.accent_wash,
                p.selection.rgb,
            ] {
                let (hue, saturation) = hue_saturation(warm);
                assert!(
                    !(90. ..=300.).contains(&hue) || saturation <= 0.25,
                    "{name} accent {warm:06x}: hue {hue:.0} sat {saturation:.2}"
                );
            }

            // Close danger red stays exclusive to titlebar close.
            for close_red in [p.titlebar_close_hover, p.titlebar_close_pressed] {
                for kind in KINDS {
                    for enabled in [false, true] {
                        for selected in [false, true] {
                            for glass in [false, true] {
                                let style = p.button(kind, enabled, selected, glass);
                                assert_ne!(style.fill.rgb, close_red, "{name} {kind:?} fill");
                                assert_ne!(style.hover.rgb, close_red, "{name} {kind:?} hover");
                                assert_ne!(style.pressed.rgb, close_red, "{name} {kind:?} pressed");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn integrated_titlebar_states_meet_contrast_and_focus_distinction() {
        for (name, p) in ALL_PALETTES {
            let bgs = [p.window_bg, p.bar_bg.composite_over(p.window_bg)];
            for bg in bgs {
                assert!(
                    contrast(p.titlebar_ink, bg) >= 4.5,
                    "{name} titlebar_ink on {bg:06x}"
                );
                assert!(
                    contrast(p.titlebar_icon, bg) >= 4.5,
                    "{name} titlebar_icon on {bg:06x}"
                );
                assert!(
                    contrast(p.titlebar_inactive_ink, bg) >= 4.5,
                    "{name} titlebar_inactive_ink on {bg:06x}"
                );
                assert!(
                    contrast(p.titlebar_inactive_icon, bg) >= 4.5,
                    "{name} titlebar_inactive_icon on {bg:06x}"
                );
                let hover_bg = p.titlebar_control_hover.composite_over(bg);
                let press_bg = p.titlebar_control_pressed.composite_over(bg);
                assert!(contrast(p.titlebar_icon, hover_bg) >= 4.5);
                assert!(contrast(p.titlebar_icon, press_bg) >= 4.5);
                assert!(contrast(p.titlebar_inactive_icon, hover_bg) >= 3.0);
            }
            assert!(contrast(p.titlebar_on_close, p.titlebar_close_hover) >= 4.5);
            assert!(contrast(p.titlebar_on_close, p.titlebar_close_pressed) >= 4.5);
            assert!(contrast(p.titlebar_ink, p.titlebar_inactive_ink) >= 1.8);
            if p.is_dark {
                assert!(luminance(p.titlebar_ink) > luminance(p.titlebar_inactive_ink));
            } else {
                assert!(luminance(p.titlebar_ink) < luminance(p.titlebar_inactive_ink));
            }
        }
    }

    #[test]
    fn timer_readouts_and_split_session_pairs_meet_design_contrast() {
        for (name, p) in ALL_PALETTES {
            let sheet_list = panel_and_overlay_surfaces(p);
            let mut surfaces = vec![p.raised, p.sheet_solid];
            for &sheet in &sheet_list {
                surfaces.extend([
                    p.well.composite_over(sheet),
                    over(p.raised, sheet, READOUT_TOP_ALPHA),
                    over(p.sheet_solid, sheet, READOUT_BASE_ALPHA),
                ]);
            }
            for bg in surfaces {
                for text in [p.muted, p.accent_text, p.ink, p.warning, p.error] {
                    assert!(contrast(text, bg) >= 4.5, "{name} {text:x}/{bg:x}");
                }
                for mark in [p.focus, p.muted, p.warning, p.error] {
                    assert!(contrast(mark, bg) >= 3.0, "{name} {mark:x}/{bg:x}");
                }
            }
        }
    }

    #[test]
    fn tint_resolve_keeps_alpha_in_glass_and_precomposites_in_solid() {
        for p in [LIGHT, DARK] {
            assert_eq!(p.control.resolve(p.sheet_solid, true), p.control);
            assert_eq!(
                p.control.resolve(p.sheet_solid, false),
                Tint::opaque(p.control.composite_over(p.sheet_solid))
            );
            assert_eq!(p.well.resolve(p.sheet_solid, true), p.well);
            assert_eq!(
                p.well.resolve(p.sheet_solid, false),
                Tint::opaque(p.well.composite_over(p.sheet_solid))
            );
        }
    }

    #[test]
    fn session_control_matches_44px_control_and_blank_swatches_keep_contrast_across_six_groups() {
        assert_eq!(SESSION_CONTROL, CONTROL);
        assert_eq!(SESSION_CONTROL, 44.0);
        assert_eq!(CHECK_RADIUS, 4.0);
        assert_eq!(CONTROL_RADIUS, 6.0);
        assert_eq!(PANEL_RADIUS, 8.0);

        for (name, p) in ALL_PALETTES {
            let track = p.control.composite_over(p.sheet_solid);
            for (surface_name, surface) in [("track", track), ("segment", p.segment)] {
                let border_color = p.control_edge.composite_over(surface);
                // Black swatch (#000000) never vanishes into Dark/OLED tracks or selected segments.
                assert!(
                    contrast(border_color, 0x000000) >= 3.0,
                    "{name} black swatch edge ({border_color:06x}) on {surface_name}"
                );
                assert!(
                    contrast(border_color, surface) >= 3.0,
                    "{name} swatch edge ({border_color:06x}) vs {surface_name} ({surface:06x})"
                );
                // White swatch (#FFFFFF) stays clearly framed on Light and pops directly on Dark/OLED.
                if p.is_dark {
                    assert!(
                        contrast(0xFFFFFF, surface) >= 3.0,
                        "{name} white swatch on {surface_name} ({surface:06x})"
                    );
                } else {
                    assert!(
                        contrast(border_color, 0xFFFFFF) >= 3.0,
                        "{name} white swatch edge ({border_color:06x}) on {surface_name}"
                    );
                }
                // Selected focus ring around the swatch meets non-text 3:1 against track & segment.
                assert!(
                    contrast(p.focus, surface) >= 3.0,
                    "{name} swatch selection ring ({:06x}) on {surface_name} ({surface:06x})",
                    p.focus
                );
            }
        }
    }
}
