use super::*;
use ferrostage_document::{DocumentOverrides, DocumentWarning, NotesLayout};

const LAYOUTS: [(&str, Option<NotesLayout>); 2] =
    [("wb-auto", None), ("wb-unsplit", Some(NotesLayout::None))];
const CHECK_CROP: usize = LAYOUTS.len() + 1;
const RESET_LAYOUT: usize = CHECK_CROP + 1;
pub(super) const ROW_COUNT: usize = RESET_LAYOUT + 1;

fn layout_label(layout: NotesLayout) -> &'static str {
    match layout {
        NotesLayout::None => "wb-unsplit",
        NotesLayout::Left => "wb-left",
        NotesLayout::Right => "wb-right",
        NotesLayout::Top => "wb-top",
        NotesLayout::Bottom => "wb-bottom",
    }
}

pub(super) struct LayoutMenuData {
    id: u64,
    options: DocumentOverrides,
    detected: NotesLayout,
    annotations: bool,
    read_only: bool,
    error: Option<String>,
}
impl LayoutMenuData {
    pub fn from_shell(shell: &Shell) -> Option<Self> {
        let crate::page_browser::ContextualSurface::LayoutNavigation { id, error, .. } =
            shell.contextual.as_ref()?
        else {
            return None;
        };
        let document = &shell.workbench.document.as_ref()?.document;
        Some(Self {
            id: *id,
            options: document.overrides,
            detected: document.layout,
            annotations: shell.state.has_annotations(),
            read_only: shell.state.stage() == SessionStage::Presenting,
            error: error.clone(),
        })
    }
    pub fn selected_layout(&self) -> usize {
        if self.read_only {
            return CHECK_CROP;
        }
        LAYOUTS
            .iter()
            .position(|(_, layout)| *layout == self.options.layout)
            .unwrap_or(CHECK_CROP)
    }
    fn intent(&self, index: usize, layout: crate::workbench::WorkbenchLayout) -> Intent {
        if index == RESET_LAYOUT {
            return Intent::ResetWorkbench {
                id: self.id,
                layout,
            };
        }
        if index == CHECK_CROP {
            return Intent::OpenCrop;
        }
        let options = match index {
            0..2 => DocumentOverrides {
                layout: LAYOUTS[index].1,
                ..self.options
            },
            _ => DocumentOverrides {
                identify_independent_notes: !self.options.identify_independent_notes,
                ..self.options
            },
        };
        Intent::Reconfigure {
            id: self.id,
            options,
        }
    }
}

/// Real document warnings stay in ordinary feedback, without an internal Debug dump.
/// Each entry pairs a language-independent stable key with its localized display text.
pub(crate) fn document_warnings(shell: &Shell) -> Vec<(String, String)> {
    let Some(session) = &shell.workbench.document else {
        return vec![];
    };
    let l = shell.locale;
    let mut warnings = session
        .document
        .warnings
        .iter()
        .map(|warning| match warning {
            DocumentWarning::AmbiguousLayout => {
                ("ambiguous".into(), l.text("ln-warning-ambiguous").into())
            }
            DocumentWarning::MixedGeometry => ("mixed".into(), l.text("ln-warning-mixed").into()),
            DocumentWarning::OverlayHeuristic => {
                ("overlays".into(), l.text("ln-warning-overlays").into())
            }
            DocumentWarning::OrphanNotes { page } => (
                format!("orphan:{}", page.0 + 1),
                l.format("ln-warning-orphan", &[("page", (page.0 + 1).to_string())]),
            ),
            DocumentWarning::MediaOutsideSlide { page, .. } => (
                format!("media:{}", page.0 + 1),
                l.format("ln-warning-media", &[("page", (page.0 + 1).to_string())]),
            ),
        })
        .collect::<Vec<(String, String)>>();
    for diagnostic in &session.document.structure_diagnostics {
        if diagnostic.field.ends_with("/ActiveContent") {
            warnings.push(if diagnostic.field.starts_with("Document/") {
                (
                    "active-doc".into(),
                    l.text("ln-warning-active-document").into(),
                )
            } else {
                (
                    format!("active-page:{}", diagnostic.page.0 + 1),
                    l.format(
                        "ln-warning-active-page",
                        &[("page", (diagnostic.page.0 + 1).to_string())],
                    ),
                )
            });
            continue;
        }
        use ferrostage_document::DiagnosticKind;
        let (reason_key, kind) = match diagnostic.kind {
            DiagnosticKind::Missing => ("missing", "ln-diagnostic-missing"),
            DiagnosticKind::Malformed => ("malformed", "ln-diagnostic-malformed"),
            DiagnosticKind::Unsupported => ("unsupported", "ln-diagnostic-unsupported"),
            DiagnosticKind::UnscaledTime => ("time", "ln-diagnostic-time"),
        };
        warnings.push((
            format!("structure:{}:{reason_key}", diagnostic.page.0 + 1),
            l.format(
                "ln-warning-structure",
                &[
                    ("page", (diagnostic.page.0 + 1).to_string()),
                    ("reason", l.text(kind).into()),
                ],
            ),
        ));
    }
    warnings.sort_by(|a, b| a.0.cmp(&b.0));
    warnings.dedup_by(|a, b| a.0 == b.0);
    warnings
}

impl Presenter {
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn layout_focus_probe(&self, window: &Window) -> (Option<usize>, bool) {
        (
            self.layout_row_focus
                .iter()
                .position(|focus| focus.is_focused(window)),
            self.layout_trigger_focus.is_focused(window),
        )
    }
    fn layout_row_enabled(&self, menu: &LayoutMenuData, index: usize) -> bool {
        !self.data.busy
            && (!menu.read_only || index >= CHECK_CROP)
            && (index != RESET_LAYOUT
                || self.data.workbench.writable
                || self.data.workbench.layout == crate::workbench::WorkbenchLayout::Previews)
    }
    pub(super) fn layout_menu_key(
        &self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(menu) = &self.data.layout_menu else {
            return false;
        };
        let key = event.keystroke.unparse();
        let current = self
            .layout_row_focus
            .iter()
            .position(|focus| focus.is_focused(window))
            .unwrap_or(menu.selected_layout());
        let next = match key.as_str() {
            "up" | "shift-tab" => Some((current + ROW_COUNT - 1) % ROW_COUNT),
            "down" | "tab" => Some((current + 1) % ROW_COUNT),
            "home" => Some(0),
            "end" => Some(ROW_COUNT - 1),
            "enter" | "space" => {
                if self.layout_row_enabled(menu, current) && !event.is_held {
                    actions::dispatch(
                        &self.shell,
                        menu.intent(current, self.visible_workbench_layout(window)),
                        cx,
                    );
                }
                None
            }
            "escape" => {
                actions::dispatch(&self.shell, Intent::CloseContextual, cx);
                None
            }
            "left" | "right" | "pageup" | "pagedown" => None,
            _ => return false,
        };
        if let Some(index) = next {
            let reverse = matches!(key.as_str(), "up" | "shift-tab" | "end");
            if let Some(index) = (0..ROW_COUNT)
                .map(|offset| {
                    if reverse {
                        (index + ROW_COUNT - offset) % ROW_COUNT
                    } else {
                        (index + offset) % ROW_COUNT
                    }
                })
                .find(|index| self.layout_row_enabled(menu, *index))
            {
                window.focus(&self.layout_row_focus[index], cx);
            }
        }
        true
    }

    pub(super) fn layout_menu_panel(&self, p: Palette, window: &Window) -> gpui::AnyElement {
        let Some(menu) = &self.data.layout_menu else {
            return div().into_any_element();
        };
        let l = self.locale;
        let width = 320f32
            .min(f32::from(window.viewport_size().width) - 24.)
            .max(200.);
        // Space below the header trigger, less the 8px gap and 12px margin.
        let available = (f32::from(window.viewport_size().height)
            - f32::from(self.layout_anchor.get().bottom())
            - 20.)
            .max(120.);
        let hover_bg = self.material.control_hover_bg(p);
        let pressed_bg = self.material.control_pressed_bg(p);
        let hairline = self.material.hairline_color(p);
        let detected = layout_label(menu.detected);
        let mut body = div()
            .id("layout-menu-body")
            .debug_selector(|| "layout-menu-body".into())
            .overflow_y_scroll()
            .track_scroll(&self.layout_scroll)
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(self.layout_group_heading("ln-layout-group", p));
        for (index, focus) in self.layout_row_focus.iter().enumerate() {
            if index == LAYOUTS.len() {
                body = body
                    .child(div().my(px(6.)).h(px(1.)).bg(hairline).flex_shrink_0())
                    .child(self.layout_group_heading("ln-page-group", p));
            }
            let (label, checked, helper) = match index {
                0 => (
                    l.text("wb-auto"),
                    menu.options.layout.is_none(),
                    Some(l.format("ln-detected", &[("layout", l.text(detected).into())])),
                ),
                1 => (
                    l.text(LAYOUTS[index].0),
                    menu.selected_layout() == index,
                    None,
                ),
                CHECK_CROP => (l.text("crop-check-entry"), false, None),
                RESET_LAYOUT => (l.text("wb-reset-layout"), false, None),
                _ => (
                    l.text("wb-independent"),
                    menu.options.identify_independent_notes,
                    Some(l.text("ln-independent-help").into()),
                ),
            };
            let accessible_label = helper
                .as_ref()
                .map_or_else(|| label.to_string(), |helper| format!("{label}. {helper}"));
            let id = match index {
                CHECK_CROP => "crop-check".to_owned(),
                RESET_LAYOUT => "reset-workbench-layout".to_owned(),
                _ => format!("layout-row-{index}"),
            };
            let enabled = self.layout_row_enabled(menu, index);
            body = body.child(
                self.activation_target(
                    id,
                    accessible_label,
                    enabled,
                    menu.intent(index, self.visible_workbench_layout(window)),
                    p,
                )
                .track_focus(&focus.clone().tab_stop(enabled))
                .anchor_scroll(Some(self.layout_row_anchors[index].clone()))
                .role(match index {
                    CHECK_CROP | RESET_LAYOUT => Role::MenuItem,
                    i if i < LAYOUTS.len() => Role::MenuItemRadio,
                    _ => Role::MenuItemCheckBox,
                })
                .when(index < CHECK_CROP, |view| {
                    view.aria_selected(checked).aria_toggled(if checked {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                })
                .flex_shrink_0()
                .child(
                    div()
                        .id(SharedString::from(format!("layout-row-{index}-face")))
                        .relative()
                        .min_h(px(36.))
                        .px(px(8.))
                        .py(px(4.))
                        .rounded(px(theme::RADIUS))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .bg(rgb(if checked { p.accent_wash } else { p.raised }))
                        .text_color(rgb(if enabled { p.ink } else { p.muted }))
                        .hover(move |style| style.bg(hover_bg))
                        .active(move |style| style.bg(pressed_bg).top(px(1.)))
                        .child(
                            div()
                                .w(px(16.))
                                .flex_shrink_0()
                                .flex()
                                .justify_center()
                                .when(checked, |view| {
                                    view.debug_selector(move || format!("layout-check-{index}"))
                                        .child(div().size(px(8.)).rounded_full().bg(rgb(p.focus)))
                                }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(self.ui_text_size(14.)))
                                .child(label)
                                .when_some(helper, |view, helper| {
                                    view.child(
                                        div()
                                            .text_size(px(self.ui_text_size(12.)))
                                            .text_color(rgb(p.muted))
                                            .child(helper),
                                    )
                                }),
                        ),
                ),
            );
        }
        self.material
            .floating(p)
            .id("layout-navigation-menu")
            .debug_selector(|| "layout-navigation-menu".into())
            .role(Role::Menu)
            .aria_label(l.text("wb-document"))
            .occlude()
            .w(px(width))
            .max_h(px(available))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(body)
            .when(menu.annotations, |view| {
                view.child(
                    div()
                        .id("layout-annotation-notice")
                        .debug_selector(|| "layout-annotation-notice".into())
                        .flex_shrink_0()
                        .text_size(px(self.ui_text_size(12.)))
                        .text_color(rgb(p.muted))
                        .child(l.text("ln-clear-notice")),
                )
            })
            .when_some(menu.error.as_ref(), |view, error| {
                view.child(
                    div()
                        .id("layout-menu-error")
                        .debug_selector(|| "layout-menu-error".into())
                        .flex_shrink_0()
                        .text_size(px(self.ui_text_size(12.)))
                        .text_color(rgb(p.error))
                        .child(error.clone()),
                )
            })
            .into_any_element()
    }

    /// Document warnings float above the workbench. Shell warnings stay inline.
    /// With `above_notice`, the stack is anchored to the top edge of the crop
    /// notice's wrapper so the two never overlap, whatever the notice's height.
    pub(super) fn document_warning_flags(
        &self,
        p: Palette,
        above_notice: bool,
    ) -> gpui::AnyElement {
        let blocked = self.data.utility_menu.is_some()
            || self.data.browser.is_some()
            || self.data.layout_menu.is_some()
            || self.data.start_menu;
        let mut stack = div()
            .id("document-warning-stack")
            .debug_selector(|| "document-warning-stack".into())
            .absolute()
            .when(above_notice, |view| {
                view.left_0().bottom(gpui::relative(1.)).mb(px(8.))
            })
            .when(!above_notice, |view| view.left(px(12.)).bottom(px(12.)))
            .max_w(px(420.))
            .flex()
            .flex_col_reverse()
            .items_start()
            .gap(px(8.));
        let hover_bg = self.material.control_hover_bg(p);
        for (index, (key, text)) in self.data.document_warnings.iter().enumerate() {
            let id = format!("document-warning-{index}");
            let dismiss_id = format!("dismiss-document-warning-{index}");
            let selector = id.clone();
            let face_id = format!("{dismiss_id}-face");
            let focus = self.warning_dismiss_focus[index]
                .clone()
                .tab_index(0)
                .tab_stop(!blocked);
            stack = stack.child(
                self.material
                    .floating(p)
                    .id(SharedString::from(id))
                    .debug_selector(move || selector)
                    .role(Role::Status)
                    .max_w(px(420.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .pl(px(12.))
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .size(px(8.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(rgb(p.warning)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .max_w(px(312.))
                            .whitespace_normal()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_size(px(self.ui_text_size(14.)))
                            .text_color(rgb(p.warning))
                            .child(text.clone()),
                    )
                    .child(
                        self.activation_target(
                            dismiss_id,
                            self.locale.text("dismiss-warning").into(),
                            true,
                            Intent::DismissDocumentWarning(key.clone()),
                            p,
                        )
                        .flex_shrink_0()
                        .track_focus(&focus)
                        .child(
                            div()
                                .id(SharedString::from(face_id))
                                .size(px(44.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(crate::theme::RADIUS))
                                .text_size(px(self.ui_text_size(16.)))
                                .text_color(rgb(p.body))
                                .hover(move |style| style.bg(hover_bg))
                                .active(|style| style.top(px(1.)))
                                .child("×"),
                        ),
                    ),
            );
        }
        stack.into_any_element()
    }

    fn layout_group_heading(&self, key: &str, p: Palette) -> Div {
        div()
            .px(px(12.))
            .py(px(4.))
            .flex_shrink_0()
            .text_size(px(self.ui_text_size(12.)))
            .text_color(rgb(p.muted))
            .child(self.locale.text(key))
    }
}
