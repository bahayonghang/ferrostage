use super::*;
use crate::settings_panel::{distinguishing_parent_labels, recent_filename};

pub(super) fn last_opened(
    locale: crate::locale::Locale,
    seconds: Option<i64>,
    zone: jiff::tz::TimeZone,
) -> String {
    seconds
        .filter(|&seconds| seconds >= 0)
        .and_then(|seconds| jiff::Timestamp::from_second(seconds).ok())
        .map(|time| {
            time.to_zoned_datetime(zone)
                .strftime("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_else(|| locale.text("recent-time-unknown").into())
}

/// Separate the template `" · {mode}"` suffix appended by
/// `Shell::configured_projection_target` so the Idle Home status strip can
/// render structured key-value copy without middot separators or mutating the
/// monitor's own name.
fn split_configured_target(target: &str, locale: crate::locale::Locale) -> (&str, Option<&str>) {
    for key in [
        "projection-shared-fullscreen",
        "projection-shared-windowed",
        "projection-separate",
    ] {
        let mode = locale.text(key);
        if let Some(monitor) = target
            .strip_suffix(mode)
            .and_then(|prefix| prefix.strip_suffix(" · "))
        {
            return (monitor, Some(mode));
        }
    }
    (target, None)
}

fn home_start_mode_label(
    locale: crate::locale::Locale,
    mode: ferrostage_settings::StartMode,
) -> &'static str {
    let key = match mode {
        ferrostage_settings::StartMode::Dual => "home-start-mode-dual",
        ferrostage_settings::StartMode::DualNotes => "home-start-mode-dual-notes",
        ferrostage_settings::StartMode::Single => "home-start-mode-single",
    };
    locale.text(key)
}

fn recent_parent_column_budget(
    viewport_width: f32,
    columns: bool,
    column_width: f32,
    meta_font_px: f32,
) -> usize {
    let side_pad = if viewport_width < 800. { 12. } else { 8. };
    let container_width = if columns {
        column_width
    } else {
        (viewport_width - 2. * side_pad).max(160.)
    };
    // Reserve panel padding (32), activation focus ring/padding (8), row face
    // padding (24), and the fixed 3px accent bar + gap (11).
    let available_px = (container_width - 76.).max(96.);
    let char_px = (meta_font_px * 0.58).max(6.);
    (available_px / char_px).floor().clamp(16., 96.) as usize
}

#[cfg(all(test, feature = "test-support"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HomeRecentDisplayProbe {
    pub raw_path: String,
    pub filename: String,
    pub displayed_parent: String,
    pub last_opened: String,
    pub aria_label: String,
    pub selected: bool,
}

#[cfg(all(test, feature = "test-support"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HomePreparationProbe {
    pub target_label: String,
    pub target_primary: String,
    pub target_mode: Option<String>,
    pub start_mode_label: String,
    pub start_mode_value: String,
}

impl Presenter {
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn home_recent_display_probe(&self, window: &Window) -> Vec<HomeRecentDisplayProbe> {
        let l = self.locale;
        let parents = self.recent_parent_labels(window);
        self.data
            .recent
            .iter()
            .zip(parents)
            .map(|(recent, displayed_parent)| {
                let path = std::path::Path::new(&recent.path);
                HomeRecentDisplayProbe {
                    raw_path: recent.path.clone(),
                    filename: recent_filename(&recent.path),
                    displayed_parent,
                    last_opened: recent.last_opened.clone(),
                    aria_label: l.format(
                        "home-preview-select",
                        &[
                            ("path", recent.path.clone()),
                            ("time", recent.last_opened.clone()),
                        ],
                    ),
                    selected: self.data.home_preview.path.as_deref() == Some(path),
                }
            })
            .collect()
    }

    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn home_preparation_probe(&self) -> HomePreparationProbe {
        let l = self.locale;
        let (primary, mode) = split_configured_target(&self.data.configured_target, l);
        HomePreparationProbe {
            target_label: l.text("home-configured-target").into(),
            target_primary: primary.into(),
            target_mode: mode.map(str::to_owned),
            start_mode_label: l.text("home-start-mode").into(),
            start_mode_value: home_start_mode_label(l, self.data.start_mode).into(),
        }
    }

    fn recent_parent_labels(&self, window: &Window) -> Vec<String> {
        let viewport_width = f32::from(window.viewport_size().width);
        let columns = viewport_width >= self.ui_text_size(840.);
        let wide_columns = viewport_width >= self.ui_text_size(1000.);
        let budget = recent_parent_column_budget(
            viewport_width,
            columns,
            self.ui_text_size(if wide_columns { 340. } else { 280. }),
            self.ui_text_size(12.),
        );
        let paths: Vec<&str> = self
            .data
            .recent
            .iter()
            .map(|recent| recent.path.as_str())
            .collect();
        distinguishing_parent_labels(&paths, budget)
    }

    pub(super) fn home_content(
        &self,
        p: Palette,
        has_error: bool,
        window: &Window,
    ) -> Stateful<Div> {
        let l = self.locale;
        let columns = window.viewport_size().width >= px(self.ui_text_size(840.));
        let wide_columns = window.viewport_size().width >= px(self.ui_text_size(1000.));
        let compact = window.viewport_size().width < px(self.ui_text_size(700.));
        let utilities = div()
            .id("home-utilities")
            .debug_selector(|| "home-utilities".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(theme::SPACE_SM))
            .child(self.home_utility("settings", l.text("settings"), Intent::Settings, p))
            .child(self.home_utility("displays", l.text("displays"), Intent::Displays, p))
            .child(
                self.button(
                    "welcome-open".into(),
                    l.text(if self.data.loading { "loading" } else { "open" })
                        .into(),
                    self.data.can_open,
                    self.data.home_preview.path.is_none(),
                    Intent::Open,
                    p,
                ),
            );
        let header = div()
            .flex()
            .gap(px(theme::SPACE_LG))
            .when(compact, |view| view.flex_col().items_start())
            .when(!compact, |view| view.items_center().justify_between())
            .child(
                div()
                    .id("home-brand")
                    .debug_selector(|| "home-brand".into())
                    .font(self.data.typography.font())
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_size(px(self.ui_text_size(24.)))
                    .line_height(px(self.ui_text_size(32.)))
                    .text_color(rgb(p.ink))
                    .child("FerroStage"),
            )
            .child(utilities);
        let history_width = self.ui_text_size(if wide_columns { 340. } else { 280. });
        let history = self
            .home_history(p, window)
            .when(columns, |view| view.w(px(history_width)).flex_shrink_0())
            .when(!columns, |view| view.w_full());
        let preview = self
            .home_preview_panel(p, window, columns, has_error)
            .when(columns, |view| view.flex_1().min_w_0())
            .when(!columns, |view| view.w_full());
        let (target_primary, target_mode) =
            split_configured_target(&self.data.configured_target, l);
        let preparation = self
            .material
            .panel(p)
            .id("home-preparation")
            .debug_selector(|| "home-preparation".into())
            .self_start()
            .max_w_full()
            .min_w_0()
            .px(px(theme::SPACE_MD))
            .py(px(theme::SPACE_SM))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(theme::SPACE_LG))
            .gap_y(px(theme::SPACE_XS))
            .text_size(px(self.ui_text_size(12.)))
            .line_height(px(self.ui_text_size(18.)))
            .child(
                div()
                    .min_w_0()
                    .max_w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(theme::SPACE_SM))
                    .child(
                        div()
                            .id("home-configured-target-label")
                            .debug_selector(|| "home-configured-target-label".into())
                            .text_color(rgb(p.muted))
                            .child(l.text("home-configured-target")),
                    )
                    .child(
                        div()
                            .id("home-configured-target")
                            .debug_selector(|| "home-configured-target".into())
                            .min_w_0()
                            .max_w_full()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(theme::SPACE_SM))
                            .child(
                                div()
                                    .min_w_0()
                                    .whitespace_normal()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.ink))
                                    .child(target_primary.to_owned()),
                            )
                            .when_some(target_mode, |view, mode| {
                                view.child(
                                    div()
                                        .px(px(theme::SPACE_SM))
                                        .rounded(px(theme::CHECK_RADIUS))
                                        .bg(self.material.control_bg(p))
                                        .text_color(rgb(p.muted))
                                        .child(mode.to_owned()),
                                )
                            }),
                    ),
            )
            .when(!compact, |view| {
                view.child(
                    div()
                        .w(px(1.))
                        .h(px(14.))
                        .flex_shrink_0()
                        .bg(self.material.hairline_color(p)),
                )
            })
            .child(
                div()
                    .min_w_0()
                    .max_w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(theme::SPACE_SM))
                    .child(
                        div()
                            .id("home-start-mode-label")
                            .debug_selector(|| "home-start-mode-label".into())
                            .text_color(rgb(p.muted))
                            .child(l.text("home-start-mode")),
                    )
                    .child(
                        div()
                            .id("home-start-mode-value")
                            .debug_selector(|| "home-start-mode-value".into())
                            .min_w_0()
                            .whitespace_normal()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(p.ink))
                            .child(home_start_mode_label(l, self.data.start_mode)),
                    ),
            );
        div()
            .id("home-content")
            .debug_selector(|| "home-content".into())
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(if columns {
                theme::SPACE_XL
            } else {
                theme::SPACE_LG
            }))
            .text_size(px(self.ui_text_size(14.)))
            .line_height(px(self.ui_text_size(22.)))
            .child(header)
            .child(
                div()
                    .flex()
                    .gap(px(if wide_columns {
                        theme::SPACE_XXL
                    } else {
                        theme::SPACE_LG
                    }))
                    .when(!columns, |view| view.flex_col())
                    .child(history)
                    .child(preview),
            )
            .child(preparation)
    }

    fn home_history(&self, p: Palette, window: &Window) -> Stateful<Div> {
        let l = self.locale;
        let hairline = self.material.hairline_color(p);
        let mut list = self
            .material
            .panel(p)
            .id("home-history")
            .debug_selector(|| "home-history".into())
            .min_w_0()
            .p(px(theme::SPACE_LG))
            .flex()
            .flex_col()
            .gap(px(0.))
            .child(
                div()
                    .pb(px(theme::SPACE_SM))
                    .mb(px(theme::SPACE_XS))
                    .border_b_1()
                    .border_color(hairline)
                    .text_size(px(self.ui_text_size(12.)))
                    .line_height(px(self.ui_text_size(18.)))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(p.muted))
                    .child(l.text("recent")),
            );
        if self.data.recent.is_empty() {
            list = list.child(
                div()
                    .id("home-empty")
                    .debug_selector(|| "home-empty".into())
                    .pt(px(theme::SPACE_SM))
                    .whitespace_normal()
                    .text_color(rgb(p.muted))
                    .child(l.text("recent-empty")),
            );
        }
        let hover_bg = self.material.control_hover_bg(p);
        let pressed_bg = self.material.control_pressed_bg(p);
        let selected_bg = p
            .selection
            .resolve(p.sheet_solid, self.material.is_glass())
            .color();
        let parent_labels = self.recent_parent_labels(window);
        for (index, (recent, parent)) in self.data.recent.iter().zip(parent_labels).enumerate() {
            if index > 0 {
                list = list.child(div().h(px(1.)).w_full().bg(hairline));
            }
            let path = std::path::Path::new(&recent.path);
            let filename = recent_filename(&recent.path);
            let selected = self.data.home_preview.path.as_deref() == Some(path);
            list = list.child(
                self.activation_target_with_double_click(
                    format!("recent-{index}"),
                    l.format(
                        "home-preview-select",
                        &[
                            ("path", recent.path.clone()),
                            ("time", recent.last_opened.clone()),
                        ],
                    ),
                    self.data.can_open,
                    Intent::HomePreview(path.into()),
                    Some(Intent::Import(path.into())),
                    p,
                )
                .aria_toggled(selected.into())
                .tooltip(self.text_tooltip(recent.path.clone(), p))
                .child(
                    div()
                        .id(SharedString::from(format!("recent-{index}-face")))
                        .debug_selector(move || format!("recent-{index}-face"))
                        .px(px(theme::SPACE_MD))
                        .py(px(theme::SPACE_SM))
                        .rounded(px(theme::CONTROL_RADIUS))
                        .when(selected, |face| face.bg(selected_bg))
                        .flex()
                        .items_center()
                        .gap(px(theme::SPACE_SM))
                        .min_w_0()
                        .text_color(rgb(p.ink))
                        .child(
                            div()
                                .id(SharedString::from(format!("recent-{index}-indicator")))
                                .debug_selector(move || format!("recent-{index}-indicator"))
                                .w(px(3.))
                                .h(px(32.))
                                .flex_shrink_0()
                                .when(selected, |slot| {
                                    slot.child(
                                        div()
                                            .debug_selector(move || {
                                                format!("recent-{index}-selected")
                                            })
                                            .size_full()
                                            .rounded(px(theme::PILL_RADIUS))
                                            .bg(rgb(p.accent)),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(theme::SPACE_XS))
                                .child(
                                    div()
                                        .id(SharedString::from(format!("recent-{index}-name")))
                                        .debug_selector(move || format!("recent-{index}-name"))
                                        .min_w_0()
                                        .truncate()
                                        .line_height(px(self.ui_text_size(22.)))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .child(filename),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!("recent-{index}-parent")))
                                        .debug_selector(move || format!("recent-{index}-parent"))
                                        .min_h(px(self.ui_text_size(20.)))
                                        .truncate()
                                        .text_size(px(self.ui_text_size(12.)))
                                        .line_height(px(self.ui_text_size(20.)))
                                        .text_color(rgb(p.muted))
                                        .child(parent),
                                )
                                .child(
                                    div()
                                        .id(SharedString::from(format!("recent-{index}-time")))
                                        .debug_selector(move || format!("recent-{index}-time"))
                                        .font(self.data.typography.numeric_font())
                                        .text_size(px(self.ui_text_size(12.)))
                                        .line_height(px(self.ui_text_size(20.)))
                                        .text_color(rgb(p.muted))
                                        .child(recent.last_opened.clone()),
                                ),
                        )
                        .when(self.data.can_open, |view| {
                            view.hover(move |style| style.bg(hover_bg))
                                .active(move |style| style.bg(pressed_bg))
                        }),
                ),
            );
        }
        if let Some(recent) = self
            .data
            .recent
            .iter()
            .enumerate()
            .find_map(|(index, recent)| {
                self.home_focus[index + 3]
                    .is_focused(window)
                    .then_some(recent)
            })
        {
            list = list.child(
                div()
                    .id("recent-full-path")
                    .debug_selector(|| "recent-full-path".into())
                    .mt(px(theme::SPACE_SM))
                    .pt(px(theme::SPACE_SM))
                    .border_t_1()
                    .border_color(hairline)
                    .max_w_full()
                    .whitespace_normal()
                    .text_size(px(self.ui_text_size(12.)))
                    .line_height(px(self.ui_text_size(18.)))
                    .text_color(rgb(p.muted))
                    .child(recent.path.clone()),
            );
        }
        list
    }

    fn home_preview_panel(
        &self,
        p: Palette,
        window: &Window,
        columns: bool,
        has_error: bool,
    ) -> Stateful<Div> {
        let l = self.locale;
        let hairline = self.material.hairline_color(p);
        let preview = &self.data.home_preview;
        let selected = preview.path.as_ref();
        // Available workspace height, with space reserved for header, metadata,
        // output summary and any pinned top error banner. Narrow windows keep a
        // compact scrollable preview.
        let error_reserve = if has_error { 64. } else { 0. };
        let height = if columns {
            (f32::from(window.viewport_size().height) - self.ui_text_size(440. + error_reserve))
                .max(220.)
        } else {
            160.
        };
        let mut picture = div()
            .id("home-preview-image")
            .debug_selector(|| "home-preview-image".into())
            .h(px(height))
            .w_full()
            .min_w_0()
            .p(px(theme::SPACE_LG))
            .rounded(px(theme::CONTROL_RADIUS))
            .border_1()
            .border_color(hairline)
            .bg(self.material.well_bg(p))
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center();
        let cache_error = self.home_textures.borrow().error().is_some();
        if preview.frame.is_some() && !cache_error {
            let cache = self.home_textures.clone();
            let token = preview.token;
            picture = picture.child(
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        cache.borrow_mut().paint(
                            token,
                            None,
                            window,
                            cx,
                            |frame, image, _, window| {
                                crate::slide_surface::paint(bounds, frame, image, None, window)
                            },
                        );
                    },
                )
                .size_full(),
            );
        } else {
            picture = picture.child(
                div()
                    .id("home-preview-status")
                    .debug_selector(|| "home-preview-status".into())
                    .max_w_full()
                    .whitespace_normal()
                    .text_color(rgb(p.muted))
                    .child(l.text(if cache_error {
                        "wb-render-failed"
                    } else if let Some(error) = preview.error {
                        error
                    } else if selected.is_some() {
                        "wb-rendering"
                    } else if self.data.recent.is_empty() {
                        "home-preview-empty"
                    } else {
                        "home-preview-choose"
                    })),
            );
        }
        let mut preview_header = div()
            .id("home-preview-header")
            .debug_selector(|| "home-preview-header".into())
            .pb(px(theme::SPACE_SM))
            .border_b_1()
            .border_color(hairline)
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(theme::SPACE_SM))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(theme::SPACE_XS))
                    .child(
                        div()
                            .text_size(px(self.ui_text_size(12.)))
                            .line_height(px(self.ui_text_size(18.)))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(p.muted))
                            .child(l.text("home-preview-title")),
                    )
                    .when_some(selected, |col, path| {
                        let path_text = path.to_string_lossy().into_owned();
                        col.child(
                            div()
                                .id("home-preview-name")
                                .debug_selector(|| "home-preview-name".into())
                                .min_w_0()
                                .truncate()
                                .text_size(px(self.ui_text_size(16.)))
                                .line_height(px(self.ui_text_size(22.)))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(p.ink))
                                .tooltip(self.text_tooltip(path_text.clone(), p))
                                .child(recent_filename(&path_text)),
                        )
                    }),
            );
        if let Some(path) = selected {
            preview_header = preview_header.child(
                div()
                    .id("home-preview-actions")
                    .debug_selector(|| "home-preview-actions".into())
                    .flex_shrink_0()
                    .max_w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(theme::SPACE_SM))
                    .child(self.button(
                        "home-open-selected".into(),
                        l.text("home-open-selected").into(),
                        self.data.can_open,
                        true,
                        Intent::Import(path.clone()),
                        p,
                    ))
                    .when(preview.error.is_some() || cache_error, |view| {
                        view.child(self.button(
                            "home-preview-retry".into(),
                            l.text("home-preview-retry").into(),
                            self.data.can_open,
                            false,
                            Intent::HomePreview(path.clone()),
                            p,
                        ))
                    }),
            );
        }
        self.material
            .panel(p)
            .id("home-preview")
            .debug_selector(|| "home-preview".into())
            .min_w_0()
            .p(px(theme::SPACE_LG))
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_MD))
            .child(preview_header)
            .child(picture)
            .when_some(selected, |view, path| {
                let path_text = path.to_string_lossy().into_owned();
                view.child(
                    div()
                        .id("home-preview-path")
                        .debug_selector(|| "home-preview-path".into())
                        .pt(px(theme::SPACE_SM))
                        .border_t_1()
                        .border_color(hairline)
                        .max_w_full()
                        .whitespace_normal()
                        .text_size(px(self.ui_text_size(12.)))
                        .line_height(px(self.ui_text_size(18.)))
                        .text_color(rgb(p.muted))
                        .child(path_text),
                )
            })
    }

    fn home_utility(&self, id: &str, label: &str, intent: Intent, p: Palette) -> Stateful<Div> {
        self.button(id.into(), label.into(), !self.data.busy, false, intent, p)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        home_start_mode_label, last_opened, recent_parent_column_budget, split_configured_target,
    };
    use crate::locale::Locale;
    use ferrostage_settings::StartMode;

    #[test]
    fn recent_dates_use_local_minutes_and_localized_unknown_values() {
        let zone = jiff::tz::TimeZone::get("America/New_York").unwrap();
        for language in ["zh-CN", "en-US"] {
            let locale = Locale::new(language);
            for timestamp in [None, Some(-1), Some(i64::MAX)] {
                assert_eq!(
                    last_opened(locale, timestamp, zone.clone()),
                    locale.text("recent-time-unknown")
                );
            }
            for (seconds, expected) in [
                (0, "1969-12-31 19:00"),
                (1_772_953_140, "2026-03-08 01:59"),
                (1_772_953_200, "2026-03-08 03:00"),
            ] {
                assert_eq!(last_opened(locale, Some(seconds), zone.clone()), expected);
            }
        }
    }

    #[test]
    fn home_preparation_helpers_strip_template_middots_and_keep_honest_copy() {
        let zh = Locale::new("zh-CN");
        assert_eq!(
            split_configured_target("屏幕 1 Headless display · 同屏全屏", zh),
            ("屏幕 1 Headless display", Some("同屏全屏"))
        );
        assert_eq!(
            split_configured_target("屏幕 2 Pro · OLED · 独立观众窗口", zh),
            ("屏幕 2 Pro · OLED", Some("独立观众窗口"))
        );
        assert_eq!(
            split_configured_target("目标不可用", zh),
            ("目标不可用", None)
        );

        let en = Locale::new("en-US");
        assert_eq!(
            split_configured_target("Display 1 Headless display · Same-screen fullscreen", en),
            ("Display 1 Headless display", Some("Same-screen fullscreen"))
        );
        assert_eq!(
            split_configured_target("Target unavailable", en),
            ("Target unavailable", None)
        );

        for locale in [zh, en] {
            for mode in [StartMode::Dual, StartMode::DualNotes, StartMode::Single] {
                let text = home_start_mode_label(locale, mode);
                assert!(!text.is_empty());
                assert!(!text.contains('·'), "start mode label had middot: {text}");
            }
        }

        let wide_budget = recent_parent_column_budget(1280., true, 340., 12.);
        let narrow_budget = recent_parent_column_budget(320., false, 340., 12.);
        assert!(wide_budget >= 32, "wide budget: {wide_budget}");
        assert!(
            (16..=36).contains(&narrow_budget),
            "narrow budget: {narrow_budget}"
        );
    }
}
