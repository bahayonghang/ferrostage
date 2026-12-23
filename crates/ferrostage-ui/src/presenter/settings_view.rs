use super::*;
use crate::settings_panel::{self, Category, Field, Kind, PanelState};
use ferrostage_settings::Settings;
use gpui::{MouseButton, canvas, relative};
use std::{cell::Cell, rc::Rc};

pub(super) struct SettingsData {
    settings: Settings,
    pub panel: PanelState,
    writable: bool,
    path: String,
    fonts: std::sync::Arc<Vec<String>>,
}
impl SettingsData {
    pub fn from_shell(shell: &Shell) -> Self {
        Self {
            settings: shell.settings.settings.clone(),
            panel: shell.preferences.clone(),
            writable: shell.settings.write_policy.is_writable(),
            path: shell.config_path().display().to_string(),
            fonts: shell.ui_fonts.clone(),
        }
    }
}

#[derive(Clone, Copy)]
struct SettingsLayout {
    viewport_width: f32,
    inset: f32,
    narrow: bool,
    rail_width: f32,
    body_offset: f32,
    body_cap: f32,
    content_pad_x: f32,
    enabled: bool,
}
impl Presenter {
    fn category_row(&self, category: Category, selected: bool, p: Palette) -> Stateful<Div> {
        let id = format!("settings-category-{}", category.id());
        let label = self.locale.text(&id).to_owned();
        let text_id = format!("{id}-label");
        let face_id = SharedString::from(format!("{id}-face"));
        let mark_id = format!("{id}-selected");
        let hover_bg = self.material.control_hover_bg(p);
        let pressed_bg = self.material.control_pressed_bg(p);
        let selected_bg = p
            .selection
            .resolve(p.sheet_solid, self.material.is_glass())
            .color();
        self.activation_target(
            id,
            label.clone(),
            true,
            Intent::SettingsCategory(category),
            p,
        )
        .group("settings-category-row")
        .rounded(px(theme::CONTROL_RADIUS + theme::FOCUS_GAP))
        .aria_toggled(if selected {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .child(
            div()
                .id(face_id)
                .relative()
                .min_h(px(theme::CONTROL))
                .px(px(theme::SPACE_LG))
                .rounded(px(theme::CONTROL_RADIUS))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(self.ui_text_size(14.)))
                .text_color(rgb(if selected { p.ink } else { p.body }))
                .when(selected, |face| face.bg(selected_bg))
                .group_hover("settings-category-row", move |face| face.bg(hover_bg))
                .group_active("settings-category-row", move |face| face.bg(pressed_bg))
                .when(selected, |face| {
                    face.child(
                        div()
                            .absolute()
                            .left(px(theme::SPACE_XS))
                            .w(px(3.))
                            .h(px(20.))
                            .rounded(px(theme::PILL_RADIUS))
                            .debug_selector(move || mark_id.clone())
                            .bg(rgb(p.accent)),
                    )
                })
                .child(div().debug_selector(move || text_id.clone()).child(label)),
        )
    }

    pub(super) fn settings_panel(
        &self,
        p: Palette,
        viewport_width: f32,
        inset: f32,
    ) -> impl IntoElement {
        let data = &self.data.preferences;
        let category = data.panel.category;
        let narrow = viewport_width < 760.;
        let rail_width = 176.;
        let gap = theme::SPACE_LG;
        let layout = SettingsLayout {
            viewport_width,
            inset,
            narrow,
            rail_width,
            body_offset: if narrow { 0. } else { rail_width + gap },
            body_cap: if category == Category::Displays {
                theme::SETTINGS_DISPLAY_WIDTH
            } else {
                theme::SETTINGS_WIDTH
            },
            content_pad_x: if narrow {
                theme::SPACE_LG
            } else {
                theme::SPACE_XL
            },
            enabled: data.writable && !self.data.busy,
        };
        let header = self.settings_header(p);
        let nav_paper = self.settings_nav_paper(category, layout, p);
        let body_paper = self.settings_body_paper(layout, p);
        let footer = self.settings_footer_paper(layout, p);
        div()
            .w_full()
            .h_full()
            .min_h_0()
            .max_w(px(layout.body_cap + layout.body_offset))
            .self_center()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_MD))
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .when(!layout.narrow, |v| v.gap(px(gap)))
                    .when(layout.narrow, |v| v.flex_col().gap(px(theme::SPACE_MD)))
                    .child(nav_paper)
                    .child(body_paper),
            )
            .child(footer)
    }

    #[inline(never)]
    fn settings_header(&self, p: Palette) -> gpui::AnyElement {
        div()
            .debug_selector(|| "settings-title".into())
            .flex_shrink_0()
            .text_size(px(self.data.typography.size(24.)))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(rgb(p.ink))
            .flex()
            .items_center()
            .justify_between()
            .child(self.locale.text("settings"))
            .child(self.button(
                "close-settings".into(),
                self.locale.text("close").into(),
                true,
                false,
                Intent::Escape,
                p,
            ))
            .into_any_element()
    }

    #[inline(never)]
    fn settings_nav_paper(
        &self,
        category: Category,
        layout: SettingsLayout,
        p: Palette,
    ) -> gpui::AnyElement {
        let mut rail_rows = div()
            .w_full()
            .rounded(px(theme::PANEL_RADIUS))
            .overflow_hidden()
            .flex()
            .gap(px(theme::SPACE_XS))
            .when(layout.narrow, |v| v.flex_wrap().p(px(theme::SPACE_SM)))
            .when(!layout.narrow, |v| v.flex_col().p(px(theme::SPACE_SM)));
        for entry in Category::ALL {
            rail_rows = rail_rows.child(self.category_row(entry, category == entry, p));
        }
        self.material
            .panel(p)
            .id("settings-nav-paper")
            .debug_selector(|| "settings-nav-paper".into())
            .flex_shrink_0()
            .flex()
            .flex_col()
            .when(layout.narrow, |v| v.w_full())
            .when(!layout.narrow, |v| v.w(px(layout.rail_width)).self_start())
            .child(rail_rows)
            .into_any_element()
    }

    #[inline(never)]
    fn settings_body_paper(&self, layout: SettingsLayout, p: Palette) -> gpui::AnyElement {
        let content = self.settings_content(layout, p);
        self.material
            .panel(p)
            .id("settings-body-paper")
            .debug_selector(|| "settings-body-paper".into())
            .flex_1()
            .min_w_0()
            .min_h_0()
            .when(layout.narrow, |v| v.w_full())
            .when(!layout.narrow, |v| v.h_full())
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .rounded(px(theme::PANEL_RADIUS))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(content),
            )
            .into_any_element()
    }

    #[inline(never)]
    fn settings_content(&self, layout: SettingsLayout, p: Palette) -> gpui::AnyElement {
        let category = self.data.preferences.panel.category;
        let l = self.locale;
        let mut content = div()
            .id(SharedString::from(format!(
                "settings-content-{}",
                category.id()
            )))
            .debug_selector(|| "settings-content".into())
            .when(category == Category::General, |v| {
                v.track_scroll(&self.settings_scroll)
            })
            .flex_1()
            .min_h_0()
            .min_w_0()
            .w_full()
            .overflow_y_scroll()
            .px(px(layout.content_pad_x))
            .pt(px(theme::SPACE_MD))
            .pb(px(theme::SPACE_XL))
            .flex()
            .flex_col()
            .gap(px(0.))
            .child(
                div()
                    .pb(px(theme::SPACE_XS))
                    .border_b_1()
                    .border_color(self.material.hairline_color(p))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_size(px(self.data.typography.size(20.)))
                    .text_color(rgb(p.ink))
                    .child(l.text(&format!("settings-category-{}", category.id()))),
            );
        if category != Category::Displays {
            content = self.settings_category_fields(content, category, layout.enabled, p);
        }
        content = match category {
            Category::General => self.settings_recent_files(content, layout.enabled, p),
            Category::Displays => self.settings_displays_section(content, layout, p),
            Category::Pointer => self.settings_pointer_section(content, p),
            Category::Keys => self.settings_keys_section(content, layout.enabled, p),
            Category::Advanced => self.settings_advanced_section(content, layout.enabled, p),
            Category::About => self.settings_about_section(content, p),
            _ => content,
        };
        content.into_any_element()
    }

    #[inline(never)]
    fn settings_category_fields(
        &self,
        mut content: gpui::Stateful<gpui::Div>,
        category: Category,
        enabled: bool,
        p: Palette,
    ) -> gpui::Stateful<gpui::Div> {
        let data = &self.data.preferences;
        let l = self.locale;
        for field in settings_panel::FIELDS
            .iter()
            .filter(|field| field.category == category)
        {
            if category == Category::General {
                let section = match field.id {
                    "general.language" => Some("settings-section-appearance"),
                    "general.reopen_last_document" => Some("settings-section-startup"),
                    "general.recent_files_limit" => Some("recent"),
                    _ => None,
                };
                if let Some(section) = section {
                    content = content.child(self.settings_section(l.text(section), p));
                }
            }
            if field.id == "general.backdrop" && !self.material.supports_backdrop_picker() {
                continue;
            }
            content = content.child(self.setting_row(*field, enabled, p));
            if field.id == "general.ui_font_family" && data.panel.font_picker.is_some() {
                content = content.child(self.font_picker(enabled, p));
            }
            if field.id == "general.ui_font_size" {
                content = content.child(
                    div()
                        .id("settings-font-preview-well")
                        .debug_selector(|| "settings-font-preview-well".into())
                        .mt(px(theme::SPACE_SM))
                        .mb(px(theme::SPACE_SM))
                        .px(px(theme::SPACE_MD))
                        .py(px(theme::SPACE_MD))
                        .bg(self.material.well_bg(p))
                        .border_1()
                        .border_color(self.material.hairline_color(p))
                        .rounded(px(theme::CONTROL_RADIUS))
                        .child(l.text("settings-font-preview"))
                        .child(
                            div()
                                .mt(px(theme::SPACE_XS))
                                .text_size(px(self.ui_text_size(12.)))
                                .text_color(rgb(p.muted))
                                .child(l.text("settings-font-scope")),
                        ),
                );
            }
        }
        content
    }

    #[inline(never)]
    fn settings_displays_section(
        &self,
        mut content: gpui::Stateful<gpui::Div>,
        layout: SettingsLayout,
        p: Palette,
    ) -> gpui::Stateful<gpui::Div> {
        if let Some(panel) = &self.data.displays {
            let paper_width = (layout.viewport_width - 2. * layout.inset - layout.body_offset)
                .clamp(0., layout.body_cap);
            let width = (paper_width - 2. - 2. * layout.content_pad_x).max(0.);
            content = content.child(crate::display_settings::view::panel(
                self,
                panel,
                self.locale,
                p,
                true,
                width,
            ));
        }
        for field in settings_panel::FIELDS
            .iter()
            .filter(|field| field.category == Category::Displays)
        {
            content = content.child(self.setting_row(*field, layout.enabled, p));
        }
        content
    }

    #[inline(never)]
    fn settings_pointer_section(
        &self,
        content: gpui::Stateful<gpui::Div>,
        p: Palette,
    ) -> gpui::Stateful<gpui::Div> {
        let pointer = &self.data.preferences.settings.pointer;
        let rgba = |color: [u8; 4], alpha: u8| {
            gpui::rgba(
                (u32::from(color[2]) << 24)
                    | (u32::from(color[1]) << 16)
                    | (u32::from(color[0]) << 8)
                    | u32::from(alpha),
            )
        };
        content.child(
            div()
                .id("pointer-live-preview")
                .mt(px(theme::SPACE_MD))
                .h(px(64.))
                .p(px(theme::SPACE_MD))
                .rounded(px(theme::CONTROL_RADIUS))
                .border_1()
                .border_color(self.material.hairline_color(p))
                .bg(self.material.well_bg(p))
                .flex()
                .items_center()
                .gap(px(theme::SPACE_XL))
                .child(
                    div()
                        .size(px((pointer.laser_radius_norm as f32 * 360.).max(2.)))
                        .rounded_full()
                        .bg(rgba(pointer.laser_color_bgra, pointer.laser_color_bgra[3])),
                )
                .child(
                    div()
                        .w(px(70.))
                        .h(px((pointer.pen_width_norm as f32 * 180.).max(1.)))
                        .bg(rgba(pointer.pen_color_bgra, pointer.pen_color_bgra[3])),
                )
                .child(div().w(px(70.)).h(px(24.)).bg(rgba(
                    pointer.pen_color_bgra,
                    (pointer.highlighter_alpha * 255.).round() as u8,
                ))),
        )
    }

    #[inline(never)]
    fn settings_keys_section(
        &self,
        mut content: gpui::Stateful<gpui::Div>,
        enabled: bool,
        p: Palette,
    ) -> gpui::Stateful<gpui::Div> {
        let data = &self.data.preferences;
        let l = self.locale;
        let accepted = crate::policy::bindings(&data.settings.keybindings, l).0;
        for (action, keys) in data.settings.keybindings.actions() {
            let mut row = div()
                .flex()
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap(px(theme::SPACE_SM))
                .py(px(theme::SPACE_MD))
                .border_b_1()
                .border_color(self.material.hairline_color(p));
            row = row.child(
                div()
                    .text_color(rgb(p.ink))
                    .child(l.text(&format!("settings-action-{action}"))),
            );
            let mut controls = div().flex().flex_wrap().gap(px(theme::SPACE_XS));
            for (index, key) in keys.iter().enumerate() {
                let valid = crate::policy::canonical_key(key)
                    .is_some_and(|key| accepted.iter().any(|(k, a)| k == &key && *a == action));
                controls = controls.child(self.button(
                    format!("binding-{action}-{index}"),
                    format!("{key} ×"),
                    enabled,
                    false,
                    Intent::RemoveBinding(action, index),
                    p,
                ));
                if !valid {
                    row = row.child(
                        div()
                            .id(SharedString::from(format!(
                                "binding-warning-{action}-{index}"
                            )))
                            .role(Role::Alert)
                            .text_size(px(self.data.typography.size(14.)))
                            .text_color(rgb(p.warning))
                            .child(l.format("settings-key-conflict", &[("key", key.clone())])),
                    );
                }
            }
            controls = controls.child(
                self.button(
                    format!("record-{action}"),
                    l.text(if data.panel.recording == Some(action) {
                        "settings-recording"
                    } else {
                        "settings-record"
                    })
                    .into(),
                    enabled,
                    data.panel.recording == Some(action),
                    Intent::RecordBinding(action),
                    p,
                ),
            );
            content = content.child(row.child(controls));
        }
        content.child(
            div()
                .mt(px(theme::SPACE_MD))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(theme::SPACE_SM))
                .child(
                    div()
                        .text_size(px(self.data.typography.size(14.)))
                        .text_color(rgb(p.muted))
                        .child(l.text("settings-key-help")),
                )
                .child(self.button(
                    "settings-reset-keys".into(),
                    l.text("settings-reset-keys").into(),
                    enabled,
                    false,
                    Intent::ResetBindings,
                    p,
                )),
        )
    }

    #[inline(never)]
    fn settings_advanced_section(
        &self,
        content: gpui::Stateful<gpui::Div>,
        enabled: bool,
        p: Palette,
    ) -> gpui::Stateful<gpui::Div> {
        let data = &self.data.preferences;
        let l = self.locale;
        content.child(
            div()
                .mt(px(theme::SPACE_MD))
                .flex()
                .flex_col()
                .gap(px(theme::SPACE_MD))
                .child(
                    div()
                        .text_size(px(self.data.typography.size(14.)))
                        .text_color(rgb(p.muted))
                        .child(l.text("settings-cache-help")),
                )
                .child(
                    div()
                        .p(px(theme::SPACE_MD))
                        .rounded(px(theme::CONTROL_RADIUS))
                        .border_1()
                        .border_color(self.material.hairline_color(p))
                        .bg(self.material.well_bg(p))
                        .child(l.text("settings-hot-reload-help")),
                )
                .child(
                    div()
                        .text_size(px(self.data.typography.size(14.)))
                        .whitespace_normal()
                        .text_color(rgb(p.muted))
                        .child(data.path.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(theme::SPACE_SM))
                        .child(self.button(
                            "settings-open-directory".into(),
                            l.text("settings-open-directory").into(),
                            enabled,
                            false,
                            Intent::OpenConfigDirectory,
                            p,
                        ))
                        .child(
                            self.button(
                                "settings-reset-all".into(),
                                l.text(if data.panel.confirm_reset {
                                    "settings-confirm-reset"
                                } else {
                                    "settings-reset-all"
                                })
                                .into(),
                                enabled,
                                data.panel.confirm_reset,
                                Intent::ResetPreferences(data.panel.confirm_reset),
                                p,
                            ),
                        ),
                ),
        )
    }

    #[inline(never)]
    fn settings_about_section(
        &self,
        mut content: gpui::Stateful<gpui::Div>,
        p: Palette,
    ) -> gpui::Stateful<gpui::Div> {
        let data = &self.data.preferences;
        let l = self.locale;
        content = content.child(div().pt(px(theme::SPACE_MD)).child(self.button(
            "about-changelog".into(),
            l.text("about-changelog").into(),
            true,
            data.panel.changelog_open,
            Intent::ToggleChangelog,
            p,
        )));
        if data.panel.changelog_open {
            for (version, key) in crate::about::CHANGELOG {
                let selector = format!("changelog-{version}");
                content = content.child(
                    div()
                        .id(SharedString::from(selector.clone()))
                        .debug_selector(move || selector.clone())
                        .flex()
                        .flex_col()
                        .gap(px(theme::SPACE_XS))
                        .py(px(theme::SPACE_MD))
                        .border_b_1()
                        .border_color(self.material.hairline_color(p))
                        .child(
                            div()
                                .text_size(px(self.ui_text_size(16.)))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(p.ink))
                                .child(*version),
                        )
                        .child(
                            div()
                                .text_size(px(self.ui_text_size(14.)))
                                .text_color(rgb(p.muted))
                                .whitespace_normal()
                                .child(l.text(key)),
                        ),
                );
            }
        }
        let text = |value: String| {
            div()
                .text_size(px(self.ui_text_size(14.)))
                .text_color(rgb(p.muted))
                .child(value)
                .into_any_element()
        };
        let built_at = crate::about::build_info()
            .and_then(|build| build.local_time(jiff::tz::TimeZone::system()));
        let built_at = match built_at {
            Some(time) => div()
                .flex()
                .items_center()
                .gap(px(theme::SPACE_SM))
                .child(text(
                    time.strftime(l.text("about-build-time-format")).to_string(),
                ))
                .child(
                    div()
                        .px(px(theme::SPACE_SM))
                        .rounded(px(theme::CHECK_RADIUS))
                        .bg(self.material.control_bg(p))
                        .text_size(px(self.ui_text_size(12.)))
                        .text_color(rgb(p.muted))
                        .child(time.strftime("UTC%:z").to_string()),
                )
                .into_any_element(),
            None => text(l.text("about-unknown").into()),
        };
        let repository = crate::about::REPOSITORY;
        let repository = self
            .activation_target(
                "about-repository-link".into(),
                repository.into(),
                true,
                Intent::OpenRepository,
                p,
            )
            .role(Role::Link)
            .rounded(px(theme::CHECK_RADIUS))
            .text_size(px(self.ui_text_size(14.)))
            .text_color(rgb(p.accent_text))
            .hover(|style| style.underline())
            .child(repository)
            .into_any_element();
        for (key, value) in [
            ("about-version", text(crate::about::VERSION.to_owned())),
            (
                "about-author",
                text(crate::about::AUTHORS.replace(':', ", ")),
            ),
            ("about-build-time", built_at),
            ("about-license", text(crate::about::LICENSE.to_owned())),
            ("about-repository", repository),
        ] {
            content = content.child(
                div()
                    .id(SharedString::from(key))
                    .debug_selector(move || key.into())
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(theme::SPACE_MD))
                    .py(px(theme::SPACE_MD))
                    .border_b_1()
                    .border_color(self.material.hairline_color(p))
                    .child(
                        div()
                            .text_size(px(self.ui_text_size(16.)))
                            .text_color(rgb(p.ink))
                            .child(l.text(key)),
                    )
                    .child(value),
            );
        }
        content
    }

    #[inline(never)]
    fn settings_footer_paper(&self, layout: SettingsLayout, p: Palette) -> gpui::AnyElement {
        let data = &self.data.preferences;
        let l = self.locale;
        let display_pending = self
            .data
            .displays
            .as_ref()
            .is_some_and(|panel| panel.roles.pending);
        let status_dot = if self.data.save_error.is_some() || data.panel.error.is_some() {
            p.error
        } else if self.data.busy || self.data.dirty || !data.writable || display_pending {
            p.warning
        } else {
            p.success
        };
        let mut footer = self
            .material
            .panel(p)
            .id("settings-feedback")
            .debug_selector(|| "settings-feedback".into())
            .when(!layout.narrow, |v| v.ml(px(layout.body_offset)))
            .flex_shrink_0()
            .px(px(layout.content_pad_x))
            .py(px(theme::SPACE_XS))
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_XS));
        if !data.writable {
            footer = footer.child(
                div()
                    .id("settings-readonly")
                    .role(Role::Alert)
                    .text_color(rgb(p.warning))
                    .child(l.text("settings-readonly")),
            );
        }
        if let Some(error) = &data.panel.error {
            footer = footer.child(
                div()
                    .id("settings-error")
                    .role(Role::Alert)
                    .text_color(rgb(p.error))
                    .child(l.error("settings-invalid", error)),
            );
        }
        if let Some(error) = &self.data.save_error {
            footer = footer.child(
                div()
                    .id("settings-save-error")
                    .role(Role::Alert)
                    .text_color(rgb(p.error))
                    .child(error.clone()),
            );
        }
        footer
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(theme::SPACE_SM))
                    .child(
                        div()
                            .id("settings-feedback-dot")
                            .debug_selector(|| "settings-feedback-dot".into())
                            .size(px(8.))
                            .flex_shrink_0()
                            .rounded(px(theme::PILL_RADIUS))
                            .bg(rgb(status_dot)),
                    )
                    .child(
                        div()
                            .text_size(px(self.data.typography.size(14.)))
                            .text_color(rgb(p.muted))
                            .child(l.text(if self.data.busy {
                                "settings-applying"
                            } else if self.data.dirty {
                                "settings-unsaved"
                            } else if display_pending {
                                "settings-saved-display-pending"
                            } else {
                                "settings-saved"
                            })),
                    )
                    .when(self.data.dirty, |v| {
                        v.child(self.button(
                            "settings-retry".into(),
                            l.text("retry-save").into(),
                            layout.enabled,
                            false,
                            Intent::RetrySave,
                            p,
                        ))
                    }),
            )
            .into_any_element()
    }

    #[inline(never)]
    fn settings_recent_files(
        &self,
        mut content: gpui::Stateful<gpui::Div>,
        enabled: bool,
        p: Palette,
    ) -> gpui::Stateful<gpui::Div> {
        let data = &self.data.preferences;
        let l = self.locale;
        let hairline = self.material.hairline_color(p);
        let hover_bg = self.material.control_hover_bg(p);
        let files = &data.settings.general.recent_files;
        content = content.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(theme::SPACE_MD))
                .py(px(theme::SPACE_XS))
                .child(
                    div()
                        .text_size(px(self.ui_text_size(12.)))
                        .text_color(rgb(p.muted))
                        .child(l.format(
                            "settings-recent-count",
                            &[
                                ("count", files.len().to_string()),
                                (
                                    "limit",
                                    data.settings.general.recent_files_limit.to_string(),
                                ),
                            ],
                        )),
                )
                .child(self.button(
                    "settings-clear-recent".into(),
                    l.text("settings-clear-recent").into(),
                    enabled && !files.is_empty(),
                    false,
                    Intent::ClearRecent,
                    p,
                )),
        );
        if files.is_empty() {
            content = content.child(
                div()
                    .py(px(theme::SPACE_LG))
                    .text_color(rgb(p.muted))
                    .child(l.text("recent-empty")),
            );
        }
        for (index, path) in files.iter().enumerate() {
            if index > 0 {
                content = content.child(div().h(px(1.)).w_full().bg(hairline));
            }
            let (name, parent) = settings_panel::recent_copy(path);
            content = content.child(
                div()
                    .id(SharedString::from(format!("settings-recent-{index}")))
                    .debug_selector(move || format!("settings-recent-{index}"))
                    .role(Role::ListItem)
                    .aria_label(path.clone())
                    .tab_index(0)
                    .tab_stop(true)
                    .rounded(px(theme::CONTROL_RADIUS))
                    .border(px(theme::FOCUS_WIDTH))
                    .border_color(gpui::transparent_black())
                    .focus(|style| style.border_color(rgb(p.focus)))
                    .hover(move |style| style.bg(hover_bg))
                    .tooltip(self.text_tooltip(path.clone(), p))
                    .min_h(px(theme::SETTINGS_ROW))
                    .flex_shrink_0()
                    .py(px(theme::SPACE_SM))
                    .px(px(theme::SPACE_SM))
                    .flex()
                    .flex_col()
                    .gap(px(theme::SPACE_XS))
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(p.ink))
                            .child(name),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!(
                                "settings-recent-parent-{index}"
                            )))
                            .debug_selector(move || format!("settings-recent-parent-{index}"))
                            .text_size(px(self.ui_text_size(12.)))
                            .text_color(rgb(p.muted))
                            .whitespace_normal()
                            .child(parent),
                    ),
            );
        }
        content
    }

    fn settings_control_track(&self, p: Palette) -> Div {
        div()
            .flex()
            .items_center()
            .flex_wrap()
            .rounded(px(theme::PANEL_RADIUS))
            .border_1()
            .border_color(self.material.control_edge_color(p))
            .bg(self.material.control_bg(p))
    }

    #[inline(never)]
    fn setting_row(&self, field: Field, enabled: bool, p: Palette) -> impl IntoElement {
        let data = &self.data.preferences;
        let l = self.locale;
        let value = settings_panel::value(&data.settings, field);
        let label = l.text(&format!("settings-field-{}", field.id.replace('.', "-")));
        let controls = match field.kind {
            Kind::FontFamily => self
                .settings_control_track(p)
                .flex_shrink_0()
                .max_w_full()
                .child(
                    self.button(
                        "setting-font-family".into(),
                        if value.is_empty() {
                            l.text("settings-font-default").into()
                        } else {
                            value.clone()
                        },
                        enabled,
                        data.panel.font_picker.is_some(),
                        Intent::ToggleFontPicker,
                        p,
                    )
                    .track_focus(&self.font_picker_focus.clone().tab_stop(enabled)),
                )
                .child(self.button(
                    "setting-font-default".into(),
                    l.text("settings-restore-default").into(),
                    enabled && !value.is_empty(),
                    false,
                    Intent::EditSetting(field.id, String::new()),
                    p,
                )),
            Kind::Toggle => {
                let checked = value == "true";
                self.settings_control_track(p)
                    .flex_shrink_0()
                    .max_w_full()
                    .child(
                        self.button(
                            format!("setting-{}", field.id),
                            l.text(if checked {
                                "settings-on"
                            } else {
                                "settings-off"
                            })
                            .into(),
                            enabled,
                            checked,
                            Intent::EditSetting(field.id, (!checked).to_string()),
                            p,
                        )
                        .role(Role::Switch)
                        .aria_label(if enabled {
                            label.to_owned()
                        } else {
                            l.format("disabled-label", &[("label", label.to_owned())])
                        })
                        .aria_toggled(if checked {
                            gpui::Toggled::True
                        } else {
                            gpui::Toggled::False
                        }),
                    )
            }
            Kind::Choice(choices) => {
                let mut track = self.settings_control_track(p).flex_shrink_0().max_w_full();
                if field.id == "general.backdrop" {
                    for backdrop in self.material.supported_backdrops() {
                        let choice = backdrop.as_str();
                        track = track.child(self.button(
                            format!("setting-{}-{choice}", field.id),
                            l.text(&format!("settings-choice-{choice}")).into(),
                            enabled,
                            value == choice,
                            Intent::EditSetting(field.id, choice.into()),
                            p,
                        ));
                    }
                } else {
                    for choice in choices {
                        track = track.child(self.button(
                            format!("setting-{}-{choice}", field.id),
                            l.text(&format!("settings-choice-{choice}")).into(),
                            enabled,
                            value == *choice,
                            Intent::EditSetting(field.id, (*choice).into()),
                            p,
                        ));
                    }
                }
                track
            }
            Kind::Number {
                min,
                max,
                step,
                integer,
            } => {
                let number = value.parse::<f64>().unwrap_or(min);
                let mut track = self
                    .settings_control_track(p)
                    .child(self.button(
                        format!("setting-{}-minus", field.id),
                        "−".into(),
                        enabled && number > min,
                        false,
                        Intent::EditSetting(
                            field.id,
                            number_text((number - step).max(min), integer),
                        ),
                        p,
                    ))
                    .child(self.value_editor(field, &value, enabled, p))
                    .child(self.button(
                        format!("setting-{}-plus", field.id),
                        "+".into(),
                        enabled && number < max,
                        false,
                        Intent::EditSetting(
                            field.id,
                            number_text((number + step).min(max), integer),
                        ),
                        p,
                    ));
                if field.id == "general.ui_font_size" {
                    track = track.child(self.button(
                        "setting-font-size-default".into(),
                        l.text("settings-restore-default").into(),
                        enabled && number != 16.,
                        false,
                        Intent::EditSetting(field.id, "16".into()),
                        p,
                    ));
                }
                let has_slider = matches!(
                    field.id,
                    "presenter.next_slide_ratio"
                        | "presenter.notes_ratio"
                        | "pointer.highlighter_alpha"
                        | "pointer.laser_radius_norm"
                        | "pointer.pen_width_norm"
                );
                if has_slider {
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(theme::SPACE_SM))
                        .flex_shrink_0()
                        .max_w_full()
                        .child(track)
                        .child(self.setting_slider(field, number, enabled, p))
                } else {
                    track.flex_shrink_0().max_w_full()
                }
            }
            Kind::Color => {
                let rgba = u32::from_str_radix(&value, 16).unwrap_or(0);
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(px(theme::SPACE_SM))
                    .flex_shrink_0()
                    .max_w_full()
                    .child(
                        div()
                            .size(px(theme::CONTROL))
                            .rounded(px(theme::CHECK_RADIUS))
                            .border_1()
                            .border_color(self.material.control_edge_color(p))
                            .bg(gpui::rgba(rgba)),
                    )
                    .child(
                        self.settings_control_track(p)
                            .child(self.value_editor(field, &value, enabled, p)),
                    )
            }
        };
        let mut caption = div()
            .flex_1()
            .min_w(px(180.))
            .py(px(theme::SPACE_SM))
            .child(div().text_color(rgb(p.ink)).child(label));
        let help = match field.id {
            "general.backdrop" => Some(self.material.status_key()),
            "general.theme"
                if !self.material.supports_backdrop_picker()
                    || data.settings.general.theme == ferrostage_settings::Theme::Black =>
            {
                Some(self.material.status_key())
            }
            "display.presenter_start_fullscreen" => Some("settings-restart-help"),
            "general.reopen_last_document" => Some("settings-startup-help"),
            "display.audience_fullscreen" => Some("settings-fullscreen-help"),
            "display.audience_click_to_advance" => Some("settings-click-to-advance-help"),
            _ => None,
        };
        if let Some(help) = help {
            let help_id = format!("setting-help-{}", field.id);
            caption = caption.child(
                div()
                    .id(SharedString::from(help_id.clone()))
                    .debug_selector(move || help_id.clone())
                    .mt(px(theme::SPACE_XS))
                    .text_size(px(self.ui_text_size(12.)))
                    .text_color(rgb(p.muted))
                    .child(l.text(help)),
            );
        }
        if field.id == "general.ui_font_family" && self.data.typography.missing {
            caption = caption.child(
                div()
                    .id("settings-font-fallback")
                    .role(Role::Alert)
                    .text_size(px(self.ui_text_size(12.)))
                    .text_color(rgb(p.warning))
                    .child(l.format("settings-font-missing", &[("family", value.clone())])),
            );
        }
        let row_id = format!("setting-row-{}", field.id);
        div()
            .id(SharedString::from(row_id.clone()))
            .debug_selector(move || row_id.clone())
            .when(field.id == "general.ui_font_family", |row| {
                row.anchor_scroll(Some(self.font_trigger_anchor.clone()))
            })
            .min_h(px(theme::SETTINGS_ROW))
            .flex_shrink_0()
            .py(px(theme::SPACE_XS))
            .border_b_1()
            .border_color(self.material.hairline_color(p))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(theme::SPACE_MD))
            .child(caption)
            .child(controls)
            .when(
                data.panel
                    .edit
                    .as_ref()
                    .is_some_and(|(id, _)| *id == field.id),
                |v| {
                    v.child(
                        div()
                            .w_full()
                            .text_size(px(self.ui_text_size(12.)))
                            .text_color(rgb(p.muted))
                            .child(l.text("settings-edit-help")),
                    )
                },
            )
    }
    fn settings_section(&self, label: &str, p: Palette) -> impl IntoElement {
        div()
            .pt(px(theme::SPACE_XL))
            .pb(px(theme::SPACE_SM))
            .text_size(px(self.ui_text_size(14.)))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(rgb(p.muted))
            .child(label.to_string())
    }
    pub(super) fn sync_font_picker(
        &mut self,
        p: Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.data.modal != Some(Modal::Settings)
            || self.data.preferences.panel.category != Category::General
        {
            self.settings_scroll.set_offset(gpui::Point::default());
        }
        let Some(picker) = self
            .data
            .preferences
            .panel
            .font_picker
            .as_ref()
            .filter(|_| self.data.modal == Some(Modal::Settings))
        else {
            if self.font_search.take().is_some()
                && self.data.modal == Some(Modal::Settings)
                && self.data.font_search_focus.is_focused(window)
            {
                window.focus(&self.font_picker_focus, cx);
            }
            self.last_font_candidate = None;
            return;
        };
        let size = self.ui_text_size(16.);
        let glass = self.material.is_glass();
        if let Some(search) = &self.font_search {
            search.update(cx, |field, cx| {
                field.update_style(self.locale, p, glass, size, cx);
            });
        } else {
            let focus = self.data.font_search_focus.clone();
            self.font_search = Some(cx.new(|_| {
                super::font_search::FontSearch::new(
                    self.shell.clone(),
                    focus.clone(),
                    self.locale,
                    p,
                    glass,
                    size,
                )
            }));
            window.focus(&focus, cx);
            self.font_trigger_anchor.scroll_to(window, cx);
        }
        let candidate = (picker.filter.clone(), picker.selected);
        if self.last_font_candidate.as_ref() != Some(&candidate) {
            self.font_results_scroll.scroll_to_item(picker.selected);
            self.last_font_candidate = Some(candidate);
        }
    }

    pub(super) fn font_search_key(
        &self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(search) = &self.font_search else {
            return false;
        };
        if !self.data.font_search_focus.is_focused(window) {
            return false;
        }
        // The global interceptor skipped presentation keybindings. Resume raw event
        // propagation so the field and the platform can edit or compose text.
        cx.propagate();
        if search.read(cx).composing() {
            return true;
        }
        let key = event.keystroke.unparse();
        match key.as_str() {
            "tab" => window.focus_next(cx),
            "shift-tab" => window.focus_prev(cx),
            "up" | "down" | "pageup" | "pagedown" | "enter" | "escape" => {}
            _ => return true,
        }
        actions::dispatch(&self.shell, Intent::SettingsKey { key, text: None }, cx);
        cx.stop_propagation();
        true
    }

    #[inline(never)]
    fn font_picker(&self, enabled: bool, p: Palette) -> impl IntoElement {
        let data = &self.data.preferences;
        let picker = data.panel.font_picker.as_ref().expect("open font picker");
        let matches = picker.matches(&data.fonts);
        // Keep the caret stationary as filtering changes the number of rows,
        // even when the outer settings pane is scrolled to its bottom edge.
        let result_height = px(self.ui_text_size(132.));
        let mut results = div()
            .id("settings-font-results")
            .debug_selector(|| "settings-font-results".into())
            .role(Role::ListBox)
            .track_scroll(&self.font_results_scroll)
            .overflow_y_scroll()
            .h(result_height)
            .flex()
            .flex_col();
        let effective = &self.data.typography.family;
        let hover_bg = self.material.control_hover_bg(p);
        let selected_bg = p
            .selection
            .resolve(p.sheet_solid, self.material.is_glass())
            .color();
        for (index, family) in matches.iter().copied().enumerate() {
            let applied = family.eq_ignore_ascii_case(effective);
            let candidate = picker.selected == index;
            let id = format!("font-choice-{family}");
            let intent = Intent::EditSetting("general.ui_font_family", family.into());
            results = results.child(
                self.activation_target(id, family.into(), enabled, intent, p)
                    .role(Role::ListBoxOption)
                    .aria_selected(candidate)
                    .tab_stop(false)
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .flex_shrink_0()
                    .min_h(px(theme::CONTROL))
                    .rounded(px(theme::CONTROL_RADIUS))
                    .border_color(if candidate {
                        rgb(p.focus).into()
                    } else {
                        gpui::transparent_black()
                    })
                    .when(candidate, |row| row.bg(selected_bg))
                    .hover(move |row| row.bg(hover_bg))
                    .px(px(theme::SPACE_MD))
                    .flex()
                    .items_center()
                    .gap(px(theme::SPACE_SM))
                    .child(
                        div()
                            .w(px(3.))
                            .h(px(20.))
                            .flex_shrink_0()
                            .rounded(px(theme::PILL_RADIUS))
                            .when(candidate, |bar| bar.bg(rgb(p.accent))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_normal()
                            .text_color(rgb(p.ink))
                            .child(family.to_owned()),
                    )
                    .when(applied, |row| {
                        row.child(
                            div()
                                .text_size(px(self.ui_text_size(12.)))
                                .text_color(rgb(p.body))
                                .child(self.locale.text("settings-font-applied")),
                        )
                    }),
            );
        }
        let applied = if effective == theme::SYSTEM_SANS {
            self.locale.text("settings-font-default")
        } else {
            effective
        };
        div()
            .id("settings-font-picker")
            .w_full()
            .flex_shrink_0()
            .mt(px(theme::SPACE_SM))
            .mb(px(theme::SPACE_SM))
            .rounded(px(theme::CONTROL_RADIUS))
            .border_1()
            .border_color(self.material.hairline_color(p))
            .bg(self.material.well_bg(p))
            .p(px(theme::SPACE_SM))
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_XS))
            .child(self.font_search.clone().expect("font search input"))
            .child(
                div()
                    .px(px(theme::SPACE_SM))
                    .text_size(px(self.ui_text_size(12.)))
                    .text_color(rgb(p.body))
                    .child(
                        self.locale
                            .format("settings-font-current", &[("family", applied.to_owned())]),
                    ),
            )
            .when(!matches.is_empty(), |panel| panel.child(results))
            .when(matches.is_empty(), |panel| {
                panel.child(
                    div()
                        .id("settings-font-empty")
                        .debug_selector(|| "settings-font-empty".into())
                        .role(Role::Status)
                        .h(result_height)
                        .p(px(theme::SPACE_SM))
                        .text_color(rgb(p.ink))
                        .child(self.locale.text("settings-font-empty")),
                )
            })
            .child(
                div()
                    .px(px(theme::SPACE_SM))
                    .text_size(px(self.ui_text_size(12.)))
                    .text_color(rgb(p.muted))
                    .child(self.locale.text("settings-font-key-help")),
            )
    }
    fn value_editor(
        &self,
        field: Field,
        value: &str,
        enabled: bool,
        p: Palette,
    ) -> impl IntoElement {
        let edit = self
            .data
            .preferences
            .panel
            .edit
            .as_ref()
            .filter(|(id, _)| *id == field.id);
        self.button(
            format!("setting-{}-value", field.id),
            edit.map_or_else(|| value.to_string(), |(_, text)| format!("{text} ▏")),
            enabled,
            edit.is_some(),
            Intent::BeginSettingEdit(field.id),
            p,
        )
    }
    #[inline(never)]
    fn setting_slider(
        &self,
        field: Field,
        value: f64,
        enabled: bool,
        p: Palette,
    ) -> impl IntoElement {
        let Kind::Number {
            min,
            max,
            step,
            integer,
        } = field.kind
        else {
            unreachable!()
        };
        let bounds = Rc::new(Cell::new(gpui::Bounds::<gpui::Pixels>::default()));
        let measured = bounds.clone();
        let target = self.shell.clone();
        let keyboard = target.clone();
        let drag_target = target.clone();
        let drag_bounds = bounds.clone();
        let dragging = self.settings_drag.clone();
        let move_dragging = dragging.clone();
        let up_dragging = dragging.clone();
        let out_dragging = dragging.clone();
        div()
            .id(SharedString::from(format!("slider-{}", field.id)))
            .debug_selector(move || format!("slider-{}", field.id))
            .role(Role::Slider)
            .key_context("FerroStageSettingsSlider")
            .aria_label(
                self.locale
                    .text(&format!("settings-field-{}", field.id.replace('.', "-"))),
            )
            .tab_index(0)
            .tab_stop(enabled)
            .w(px(200.))
            .h(px(theme::CONTROL))
            .relative()
            .border_1()
            .border_color(self.material.control_edge_color(p))
            .rounded(px(theme::CONTROL_RADIUS))
            .focus(|v| v.border_color(rgb(p.focus)))
            .bg(self.material.well_bg(p))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(18.))
                    .h(px(6.))
                    .rounded(px(theme::CHECK_RADIUS))
                    .w(relative(((value - min) / (max - min)).clamp(0., 1.) as f32))
                    // The only value mark on this control, so it needs 3:1 on the well.
                    .bg(rgb(p.accent)),
            )
            .child(
                canvas(move |bounds, _, _| measured.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .size_full(),
            )
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                if enabled {
                    dragging.set(Some(field.id));
                    slider_edit(&target, field, bounds.get(), event.position.x, cx);
                }
            })
            .on_mouse_move(move |event, _, cx| {
                if enabled
                    && move_dragging.get() == Some(field.id)
                    && event.pressed_button == Some(MouseButton::Left)
                {
                    slider_edit(&drag_target, field, drag_bounds.get(), event.position.x, cx);
                }
            })
            .on_mouse_up(MouseButton::Left, move |_, _, _| up_dragging.set(None))
            .on_mouse_up_out(MouseButton::Left, move |_, _, _| out_dragging.set(None))
            .on_key_down(move |event, _, cx| {
                if !enabled {
                    return;
                }
                let next = match event.keystroke.key.as_str() {
                    "left" | "down" => (value - step).max(min),
                    "right" | "up" => (value + step).min(max),
                    "home" => min,
                    "end" => max,
                    _ => return,
                };
                actions::dispatch(
                    &keyboard,
                    Intent::EditSetting(field.id, number_text(next, integer)),
                    cx,
                );
                cx.stop_propagation();
            })
    }
}
fn number_text(value: f64, integer: bool) -> String {
    if integer {
        format!("{value:.0}")
    } else {
        format!("{value:.4}")
    }
}
fn slider_edit(
    target: &WeakEntity<Shell>,
    field: Field,
    bounds: gpui::Bounds<gpui::Pixels>,
    x: gpui::Pixels,
    cx: &mut gpui::App,
) {
    let Kind::Number {
        min,
        max,
        step,
        integer,
    } = field.kind
    else {
        return;
    };
    if bounds.size.width <= px(0.) {
        return;
    }
    let fraction = f64::from((x - bounds.origin.x) / bounds.size.width).clamp(0., 1.);
    let value = ((min + (max - min) * fraction) / step).round() * step;
    actions::dispatch(
        target,
        Intent::EditSetting(field.id, number_text(value.clamp(min, max), integer)),
        cx,
    );
}
