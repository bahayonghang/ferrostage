use super::*;
use crate::workbench::{AuxiliaryMode, AuxiliaryView, ReadyFrame, Surface, Tool, WorkbenchLayout};
use ferrostage_core::{AudienceProjectionSnapshot, PresentationCommand as Command};
use gpui::{MouseButton, canvas};
use std::{cell::Cell, rc::Rc, time::Instant};

/// Visible presentation-timer state; the readout shows it with a mark and label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TimerPhase {
    /// Ready with nothing to resume.
    Fresh,
    Running,
    Paused,
    /// Ready after a stop that Resume can continue.
    Stopped,
}

pub(super) struct WorkbenchData {
    pub frames: Vec<(Surface, ReadyFrame)>,
    pub surfaces: Vec<Surface>,
    note_aspects: Vec<(usize, f32)>,
    failed_surfaces: Vec<Surface>,
    pub(super) layout: WorkbenchLayout,
    previews_ratio: f64,
    return_label: Option<String>,
    return_paint: Option<Rc<()>>,
    has_next: bool,
    next_aspect: f32,
    lookahead_aspect: f32,
    pub(super) auxiliary_view: AuxiliaryView,
    can_switch_auxiliary: bool,
    pub(super) outline: Vec<ferrostage_document::OutlineEntry>,
    outline_partial: bool,
    pub(super) current_outline: Option<usize>,
    pub(super) generation: ferrostage_core::DocumentGeneration,
    has_current_notes: bool,
    pub overlay: AudienceProjectionSnapshot,
    pub media: Vec<ferrostage_core::AudienceMediaFrame>,
    slots: Vec<crate::media_playback::SlotView>,
    pub(super) settings: ferrostage_settings::PresenterSettings,
    pointer: ferrostage_settings::PointerSettings,
    pub(super) tool: Tool,
    pub(super) grid_start: usize,
    pub steps: Vec<ferrostage_core::PhysicalPage>,
    pub progress: String,
    progress_pages: (usize, usize),
    progress_step: String,
    timer: String,
    timer_label: &'static str,
    phase: TimerPhase,
    /// Formatted frozen time Resume continues from, when the session can resume.
    pub(super) resumable: Option<String>,
    pub(super) pending_start: Option<crate::shell::StartTimer>,
    clock: Option<String>,
    warning: u8,
    limit_reached: bool,
    paused: bool,
    timed: bool,
    pub(super) autoplay_paused: bool,
    pub budget: usize,
    debug: Option<String>,
    pub(super) writable: bool,
}
impl WorkbenchData {
    pub fn from_shell(shell: &Shell) -> Self {
        let mut data = Self::capture(shell);
        // Resume continues the frozen value the readout already shows.
        data.resumable = (data.phase == TimerPhase::Stopped).then(|| data.timer.clone());
        data
    }
    fn capture(shell: &Shell) -> Self {
        let elapsed = shell.state.elapsed_at(Instant::now()).as_secs();
        let timer = &shell.settings.settings.timer;
        let target = u64::from(timer.target_minutes) * 60;
        let remaining = target.saturating_sub(elapsed);
        let seconds = if timer.mode == ferrostage_settings::TimerMode::CountUp {
            elapsed
        } else {
            target.abs_diff(elapsed)
        };
        let session = shell.workbench.document.as_ref();
        let page = shell.state.current_page();
        let (progress, progress_pages, progress_step) = session
            .map(|s| {
                let map = &s.document.slide_map;
                let logical = map.logical_for(page).map_or(0, |l| l.0);
                let group = map.groups().get(logical);
                let step = group
                    .and_then(|g| g.iter().position(|p| *p == page))
                    .unwrap_or(0);
                let full = shell.locale.format(
                    "wb-progress",
                    &[
                        ("slide", (logical + 1).to_string()),
                        ("slides", map.groups().len().to_string()),
                        ("step", (step + 1).to_string()),
                        ("steps", group.map_or(1, Vec::len).to_string()),
                        ("page", (page.0 + 1).to_string()),
                        ("pages", s.document.page_count.to_string()),
                    ],
                );
                let mut overlay = String::new();
                if group.is_some_and(|group| group.len() > 1) {
                    overlay = shell.locale.format(
                        "wb-step-compact",
                        &[
                            ("step", (step + 1).to_string()),
                            ("steps", group.map_or(1, Vec::len).to_string()),
                        ],
                    );
                }
                (full, (logical + 1, map.groups().len()), overlay)
            })
            .unwrap_or_default();
        let overlay = shell.state.audience_snapshot();
        let layout = shell.workbench_layout();
        let crop = shell.state.slide_crop();
        let next_page = session.and_then(|session| {
            session
                .document
                .slide_map
                .next_step(page)
                .filter(|next| *next != page)
        });
        let lookahead_candidate = session.and_then(|session| {
            crate::workbench::lookahead_step(&session.document.slide_map, page)
        });
        let auxiliary_view = if layout == WorkbenchLayout::Previews {
            shell.workbench.auxiliary_view_for_previews(page)
        } else {
            AuxiliaryView::None
        };
        let has_directory = session.is_some_and(|session| !session.document.outline.is_empty());
        let can_switch_auxiliary =
            layout == WorkbenchLayout::Previews && has_directory && lookahead_candidate.is_some();
        let lookahead_active = matches!(auxiliary_view, AuxiliaryView::Lookahead(_));
        let frame_aspect = |surface: Surface| {
            shell.workbench.frame(surface).and_then(|ready| {
                let w = ready.frame.width() as f32;
                let h = ready.frame.height() as f32;
                (w > 0. && h > 0.).then_some((w / h).clamp(0.35, 4.0))
            })
        };
        let next_aspect = next_page
            .and_then(|next| shell.workbench.page_aspect(next, crop))
            .or_else(|| frame_aspect(Surface::Next))
            .or_else(|| shell.workbench.page_aspect(page, crop))
            .unwrap_or(16. / 9.);
        let lookahead_aspect = match auxiliary_view {
            AuxiliaryView::Lookahead(lookahead_page) => shell
                .workbench
                .page_aspect(lookahead_page, crop)
                .or_else(|| frame_aspect(Surface::Lookahead))
                .unwrap_or(next_aspect),
            AuxiliaryView::None | AuxiliaryView::Directory => next_aspect,
        };
        let (outline, outline_partial, current_outline) = if layout == WorkbenchLayout::Previews {
            session
                .map(|s| {
                    (
                        s.document.outline.clone(),
                        s.document.outline_partial,
                        s.document.current_outline_entry(page),
                    )
                })
                .unwrap_or_default()
        } else {
            (Vec::new(), false, None)
        };
        Self {
            note_aspects: shell.workbench.note_aspects(),
            failed_surfaces: shell.workbench.failed_surfaces(),
            layout,
            previews_ratio: shell.workbench.previews_ratio.unwrap_or(0.3),
            return_label: shell.return_label(),
            return_paint: shell.ready_return_token(),
            has_next: next_page.is_some(),
            next_aspect,
            lookahead_aspect,
            auxiliary_view,
            can_switch_auxiliary,
            outline,
            outline_partial,
            current_outline,
            generation: shell.state.generation(),
            has_current_notes: session.is_some_and(|session| {
                ferrostage_document::notes_crop(session.document.layout).is_some()
                    || !session.document.notes_pages_for(page).is_empty()
            }),
            frames: shell
                .workbench
                .frames
                .iter()
                .filter(|(surface, _)| match surface {
                    Surface::Thumbnail(index) => {
                        shell.workbench.grid
                            && *index >= shell.workbench.grid_start
                            && *index
                                < shell.workbench.grid_start
                                    + shell.settings.settings.presenter.grid_visible_pages as usize
                    }
                    Surface::Lookahead => lookahead_active,
                    _ => true,
                })
                .cloned()
                .collect(),
            surfaces: shell
                .workbench
                .requested_surfaces()
                .into_iter()
                .filter(|surface| match surface {
                    Surface::Thumbnail(index) => {
                        shell.workbench.grid
                            && *index >= shell.workbench.grid_start
                            && *index
                                < shell.workbench.grid_start
                                    + shell.settings.settings.presenter.grid_visible_pages as usize
                    }
                    Surface::Lookahead => lookahead_active,
                    _ => true,
                })
                .collect(),
            overlay,
            media: shell
                .media
                .frames(&shell.state, session.map(|s| &s.document)),
            slots: shell
                .media
                .slots(&shell.state, session.map(|s| &s.document)),
            settings: shell.settings.settings.presenter.clone(),
            pointer: shell.settings.settings.pointer.clone(),
            tool: shell.workbench.tool,
            grid_start: shell.workbench.grid_start,
            steps: session
                .map(|s| s.document.slide_map.steps().to_vec())
                .unwrap_or_default(),
            progress,
            progress_pages,
            progress_step,
            timer: format!(
                "{}{:02}:{:02}",
                if elapsed > target && timer.mode == ferrostage_settings::TimerMode::CountDown {
                    "−"
                } else {
                    ""
                },
                seconds / 60,
                seconds % 60
            ),
            timer_label: if timer.mode == ferrostage_settings::TimerMode::CountUp {
                "wb-elapsed"
            } else if elapsed > target {
                "wb-overtime"
            } else {
                "wb-remaining"
            },
            clock: shell
                .settings
                .settings
                .presenter
                .show_clock
                .then(|| jiff::ZonedDateTime::now().strftime("%H:%M:%S").to_string()),
            warning: if remaining <= u64::from(timer.warn_red_remaining_min) * 60 {
                2
            } else if remaining <= u64::from(timer.warn_yellow_remaining_min) * 60 {
                1
            } else {
                0
            },
            limit_reached: elapsed >= target,
            paused: shell.state.is_timer_paused(),
            phase: match shell.state.stage() {
                SessionStage::Presenting if shell.state.is_timer_paused() => TimerPhase::Paused,
                SessionStage::Presenting => TimerPhase::Running,
                _ if shell.resumable_elapsed().is_some() => TimerPhase::Stopped,
                _ => TimerPhase::Fresh,
            },
            resumable: None,
            pending_start: shell.pending_start(),
            timed: shell.has_authored_timing(),
            autoplay_paused: shell.autoplay_paused(),
            budget: shell.settings.settings.cache.l1_gpu_mib as usize * 1024 * 1024 / 2,
            debug: shell.settings.settings.general.debug_overlay.then(|| {
                format!(
                    "CPU frames {} · {} bytes · raster {:.2} ms",
                    shell.workbench.frames.len(),
                    shell.workbench.bytes(),
                    shell.workbench.render_ms
                )
            }),
            writable: shell.settings.write_policy == ferrostage_settings::WritePolicy::Writable,
        }
    }
}
impl Presenter {
    fn frame(&self, surface: Surface) -> Option<&ReadyFrame> {
        self.data
            .workbench
            .frames
            .iter()
            .find(|(s, _)| *s == surface)
            .map(|(_, f)| f)
    }
    pub(super) fn picture(&self, surface: Surface, interactive: bool) -> gpui::AnyElement {
        if surface == Surface::Next && !self.data.workbench.has_next {
            return div()
                .id("next-end")
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .debug_selector(|| "next-end".into())
                .child(self.locale.text("wb-end"))
                .into_any_element();
        }
        let frame = self
            .frame(surface)
            .map(|frame| frame.frame.clone())
            .or_else(|| self.textures.borrow().frame(surface));
        let Some(frame) = frame else {
            let measure_loading = surface == Surface::Lookahead
                || (surface == Surface::Next
                    && self.data.workbench.layout == WorkbenchLayout::Previews);
            let size_target = self.shell.clone();
            return div()
                .id(SharedString::from(format!("surface-loading-{surface:?}")))
                .debug_selector(move || format!("surface-loading-{surface:?}"))
                .relative()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .when(measure_loading, |view| {
                    view.child(
                        canvas(
                            move |bounds, window, cx| {
                                let scale = window.scale_factor();
                                let target = ferrostage_pdf::PixelSize {
                                    width: (f32::from(bounds.size.width) * scale)
                                        .round()
                                        .clamp(1., 8192.)
                                        as u32,
                                    height: (f32::from(bounds.size.height) * scale)
                                        .round()
                                        .clamp(1., 8192.)
                                        as u32,
                                };
                                actions::dispatch(
                                    &size_target,
                                    Intent::SurfaceSize(surface, target),
                                    cx,
                                );
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                })
                .child(self.locale.text(
                    if self.data.workbench.failed_surfaces.contains(&surface) {
                        "wb-render-failed"
                    } else {
                        "wb-rendering"
                    },
                ))
                .into_any_element();
        };
        let return_paint = (surface == Surface::Current)
            .then(|| {
                self.data
                    .workbench
                    .return_paint
                    .clone()
                    .zip(self.frame(surface).map(|f| f.request))
            })
            .flatten();
        let return_target = self.shell.clone();
        let textures = self.textures.clone();
        let paint_ms = self.paint_ms.clone();
        let preview_trace = if surface == Surface::Current
            && tracing::enabled!(target: "ferrostage_perf", tracing::Level::INFO)
        {
            self.frame(surface)
                .map(|ready| (self.traced_preview.clone(), ready.request))
        } else {
            None
        };
        let bounds = Rc::new(Cell::new(gpui::Bounds::default()));
        let paint_bounds = bounds.clone();
        let input_bounds = bounds.clone();
        let size_target = self.shell.clone();
        let overlay = interactive.then(|| self.data.workbench.overlay.clone());
        let media = if interactive {
            self.data.workbench.media.clone()
        } else {
            vec![]
        };
        let media_slots = self.data.workbench.slots.clone();
        let unavailable = self.locale.text("media-slot-unavailable");
        let placeholders = if interactive {
            media_slots
                .iter()
                .filter(|s| s.error.is_some())
                .map(|s| (s.rect, unavailable))
                .collect::<Vec<_>>()
        } else {
            vec![]
        };
        let target = self.shell.clone();
        let down_target = target.clone();
        let up_target = target.clone();
        let leave_target = target.clone();
        let down_bounds = bounds.clone();
        let move_bounds = bounds.clone();
        let tool = self.data.workbench.tool;
        let pointer = self.data.workbench.pointer.clone();
        let drawing = self.drawing.clone();
        let down_drawing = drawing.clone();
        let up_drawing = drawing.clone();
        let leave_drawing = drawing.clone();
        let width = frame.width();
        let height = frame.height();
        div()
            .id(SharedString::from(format!("surface-{surface:?}")))
            .debug_selector(|| format!("surface-{surface:?}"))
            .size_full()
            .when(
                !matches!(surface, Surface::Thumbnail(_) | Surface::Lookahead)
                    && !(surface == Surface::Next
                        && self.data.workbench.layout == WorkbenchLayout::Previews),
                |view| view.min_h(px(70.)),
            )
            .when_some(letterbox(surface), |view, fill| view.bg(rgb(fill)))
            .relative()
            .overflow_hidden()
            .child(
                canvas(
                    move |bounds, window, cx| {
                        if !matches!(surface, Surface::Thumbnail(_)) {
                            let scale = window.scale_factor();
                            let target = ferrostage_pdf::PixelSize {
                                width: (f32::from(bounds.size.width) * scale)
                                    .round()
                                    .clamp(1., 8192.) as u32,
                                height: (f32::from(bounds.size.height) * scale)
                                    .round()
                                    .clamp(1., 8192.)
                                    as u32,
                            };
                            actions::dispatch(
                                &size_target,
                                Intent::SurfaceSize(surface, target),
                                cx,
                            );
                        }
                        paint_bounds.set(crate::slide_surface::fit(bounds, width, height));
                    },
                    move |bounds, _, window, cx| {
                        let started = Instant::now();
                        let current = crate::slide_surface::composite(
                            &mut textures.borrow_mut(),
                            (surface, bounds),
                            overlay.as_ref(),
                            crate::slide_surface::MediaLayers {
                                frames: &media,
                                placeholders: &placeholders,
                            },
                            Surface::Media,
                            window,
                            cx,
                        );
                        if !current {
                            input_bounds.set(gpui::Bounds::default());
                        }
                        if current && let Some((token, request)) = &return_paint {
                            actions::dispatch(
                                &return_target,
                                Intent::ReturnPreviewPainted {
                                    source: window.window_handle().window_id(),
                                    token: token.clone(),
                                    request: *request,
                                },
                                cx,
                            );
                        }
                        if surface == Surface::Current {
                            paint_ms.set(started.elapsed().as_secs_f64() * 1000.);
                            if current
                                && let Some((seen, request)) = &preview_trace
                                && seen.get() != Some(request.generation)
                            {
                                seen.set(Some(request.generation));
                                crate::perf::mark!(
                                    "perf_preview",
                                    generation = request.generation.0,
                                    page = request.page.0,
                                    width,
                                    height
                                );
                            }
                        }
                    },
                )
                .size_full(),
            )
            .when(interactive, |view| {
                view.on_mouse_down(MouseButton::Left, move |event, _, cx| {
                    // Drawing and media own this surface. Stop before the pane's
                    // completed click can dispatch Next.
                    if tool != Tool::Navigate {
                        cx.stop_propagation();
                    }
                    if let Some(point) =
                        crate::slide_surface::normalize(down_bounds.get(), event.position)
                    {
                        if tool == Tool::Navigate
                            && let Some(slot) = media_slots.iter().find(|s| {
                                point.0 >= s.rect.x
                                    && point.0 <= s.rect.x + s.rect.w
                                    && point.1 >= s.rect.y
                                    && point.1 <= s.rect.y + s.rect.h
                            })
                        {
                            actions::dispatch(&down_target, Intent::Media(slot.id), cx);
                            cx.stop_propagation();
                            return;
                        }
                        down_drawing.set(true);
                        if matches!(tool, Tool::Pen | Tool::Highlighter) {
                            let mut color = pointer.pen_color_bgra;
                            if tool == Tool::Highlighter {
                                color[3] = (pointer.highlighter_alpha * 255.).round() as u8;
                            }
                            actions::dispatch(
                                &down_target,
                                Intent::Core(Command::BeginStroke {
                                    color,
                                    width: pointer.pen_width_norm as f32
                                        * if tool == Tool::Highlighter { 4. } else { 1. },
                                    is_highlighter: tool == Tool::Highlighter,
                                }),
                                cx,
                            );
                            actions::dispatch(
                                &down_target,
                                Intent::Core(Command::AppendStrokePoint(point)),
                                cx,
                            );
                        } else if tool == Tool::Eraser {
                            actions::dispatch(
                                &down_target,
                                Intent::Core(Command::EraseStrokeAt(point)),
                                cx,
                            );
                        }
                    }
                })
                .on_mouse_move(move |event, _, cx| {
                    let point = crate::slide_surface::normalize(move_bounds.get(), event.position);
                    if tool == Tool::Laser {
                        actions::dispatch(
                            &target,
                            Intent::Core(Command::UpdateLaserPointer(point)),
                            cx,
                        );
                    }
                    if drawing.get()
                        && event.pressed_button == Some(MouseButton::Left)
                        && let Some(point) = point
                    {
                        if matches!(tool, Tool::Pen | Tool::Highlighter) {
                            actions::dispatch(
                                &target,
                                Intent::Core(Command::AppendStrokePoint(point)),
                                cx,
                            );
                        } else if tool == Tool::Eraser {
                            actions::dispatch(
                                &target,
                                Intent::Core(Command::EraseStrokeAt(point)),
                                cx,
                            );
                        }
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    up_drawing.set(false);
                    actions::dispatch(&up_target, Intent::Core(Command::EndStroke), cx);
                })
                .on_hover(move |hovered, _, cx| {
                    if !hovered {
                        leave_drawing.set(false);
                        actions::dispatch(
                            &leave_target,
                            Intent::Core(Command::UpdateLaserPointer(None)),
                            cx,
                        );
                        actions::dispatch(&leave_target, Intent::Core(Command::EndStroke), cx);
                    }
                })
            })
            .into_any_element()
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn timing_probe(&self) -> (&str, &'static str, bool) {
        let data = &self.data.workbench;
        (&data.timer, data.timer_label, data.paused)
    }
    pub(super) fn clock_readout(&self, p: Palette) -> Option<gpui::AnyElement> {
        self.data.workbench.clock.as_ref().map(|clock| {
            div()
                .id("presenter-clock")
                .debug_selector(|| "presenter-clock".into())
                .accessibility_id("presenter-clock")
                .role(Role::Time)
                .aria_label(self.locale.format("wb-clock", &[("time", clock.clone())]))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(theme::SPACE_XS))
                .px(px(theme::SPACE_SM))
                .py(px(theme::SPACE_XS))
                .rounded(px(theme::READOUT_RADIUS))
                .bg(self.material.well_bg(p))
                .border_1()
                .border_color(self.material.hairline_color(p))
                .font(self.data.typography.numeric_font())
                .font_weight(gpui::FontWeight::NORMAL)
                .text_size(px(self.data.typography.size(14.)))
                .text_color(rgb(p.muted))
                .child(
                    div()
                        .relative()
                        .size(px(self.ui_text_size(14.)))
                        .rounded_full()
                        .border(px(1.5))
                        .border_color(rgb(p.muted))
                        .child(
                            div()
                                .absolute()
                                .left(gpui::relative(0.45))
                                .top(gpui::relative(0.14))
                                .w(px(1.5))
                                .h(gpui::relative(0.40))
                                .bg(rgb(p.muted)),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(gpui::relative(0.45))
                                .top(gpui::relative(0.48))
                                .w(gpui::relative(0.32))
                                .h(px(1.5))
                                .bg(rgb(p.muted)),
                        ),
                )
                .child(clock.clone())
                .into_any_element()
        })
    }
    /// Label key the readout shows; state labels outrank threshold labels.
    fn readout_label(data: &WorkbenchData) -> &'static str {
        let overtime = data.timer_label == "wb-overtime";
        match data.phase {
            TimerPhase::Paused => "wb-timer-paused",
            TimerPhase::Stopped => "wb-timer-stopped",
            TimerPhase::Running if !overtime && data.warning == 2 => {
                if data.limit_reached {
                    "wb-timer-limit"
                } else {
                    "wb-timer-near-limit"
                }
            }
            TimerPhase::Running if !overtime && data.warning == 1 => "wb-timer-low",
            _ => data.timer_label,
        }
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn readout_probe(
        &self,
    ) -> (
        TimerPhase,
        &'static str,
        Option<&str>,
        Option<crate::shell::StartTimer>,
    ) {
        let data = &self.data.workbench;
        (
            data.phase,
            Self::readout_label(data),
            data.resumable.as_deref(),
            data.pending_start,
        )
    }
    /// 8px state mark: dot (running), ring (paused), square (stopped) or an
    /// empty reserved slot, so state never relies on colour alone.
    fn timer_mark(phase: TimerPhase, warning: u8, p: Palette) -> gpui::AnyElement {
        let mark = div().size(px(8.)).flex_shrink_0();
        match phase {
            TimerPhase::Running => mark
                .debug_selector(|| "timer-mark-running".into())
                .rounded_full()
                .bg(rgb(match warning {
                    2 => p.error,
                    1 => p.warning,
                    _ => p.focus,
                })),
            TimerPhase::Paused => mark
                .debug_selector(|| "timer-mark-paused".into())
                .rounded_full()
                .border(px(1.5))
                .border_color(rgb(p.muted)),
            TimerPhase::Stopped => mark
                .debug_selector(|| "timer-mark-stopped".into())
                .rounded(px(1.))
                .bg(rgb(p.muted)),
            TimerPhase::Fresh => mark.debug_selector(|| "timer-mark-fresh".into()),
        }
        .into_any_element()
    }
    pub(super) fn timer_panel(&self, p: Palette, window: &Window) -> gpui::AnyElement {
        let data = &self.data.workbench;
        let presenting = self.data.stage == SessionStage::Presenting;
        // A session that has not started cannot be running low.
        let warning = if data.phase == TimerPhase::Fresh {
            0
        } else {
            data.warning
        };
        let label = self.locale.text(Self::readout_label(data));
        let mut accessible = format!("{label} {}", data.timer);
        if warning > 0 {
            accessible.push_str(". ");
            accessible.push_str(self.locale.text(if warning == 2 {
                "wb-timer-red"
            } else {
                "wb-timer-yellow"
            }));
        }
        let digit_size = px(self.ui_text_size(30.));
        let font = gpui::Font {
            weight: gpui::FontWeight::SEMIBOLD,
            ..self.data.typography.numeric_font()
        };
        // Keep space for a sign and three minute digits in the actual presenter font.
        let sample = "−888:88";
        let run = gpui::TextRun {
            len: sample.len(),
            font: font.clone(),
            color: rgb(p.ink).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let digit_width = window
            .text_system()
            .shape_line(sample.into(), digit_size, &[run], None)
            .width();
        let digits_ink = match (warning, data.phase) {
            (2, _) => p.error,
            (1, _) => p.warning,
            (_, TimerPhase::Running) => p.accent_text,
            _ => p.ink,
        };
        let readout_border = p
            .sheet_edge
            .resolve(p.window_bg, self.material.is_glass())
            .color();
        let readout = div()
            .id("timer-readout")
            .debug_selector(|| "timer-readout".into())
            .accessibility_id("presenter-timer")
            .role(Role::Timer)
            .aria_label(accessible)
            .flex_shrink_0()
            .px(px(theme::SPACE_MD))
            .py(px(theme::SPACE_XS))
            .flex()
            .items_center()
            .gap(px(theme::SPACE_SM))
            .rounded(px(theme::READOUT_RADIUS))
            .bg(self.material.readout(p))
            .border_1()
            .border_color(readout_border)
            .child(Self::timer_mark(data.phase, warning, p))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .min_w(digit_width)
                    .child(
                        div()
                            .id("presenter-timer-label")
                            .debug_selector(|| "presenter-timer-label".into())
                            .font_weight(gpui::FontWeight::NORMAL)
                            .text_size(px(self.ui_text_size(12.)))
                            .line_height(px(self.ui_text_size(16.)))
                            .text_color(rgb(p.muted))
                            .child(label),
                    )
                    .child(
                        div()
                            .id("presenter-timer-digits")
                            .debug_selector(|| "presenter-timer-digits".into())
                            .font(font)
                            .text_size(digit_size)
                            .line_height(px(self.ui_text_size(32.)))
                            .text_color(rgb(digits_ink))
                            .child(data.timer.clone()),
                    ),
            );
        div()
            .id("presenter-timer")
            .debug_selector(|| "presenter-timer".into())
            .max_w_full()
            .min_w_0()
            .flex()
            .flex_wrap()
            .justify_center()
            .items_center()
            .gap(px(theme::SPACE_SM))
            .child(readout)
            .when(presenting, |v| {
                v.child(
                    self.segmented(p)
                        .id("timer-controls")
                        .debug_selector(|| "timer-controls".into())
                        .child(
                            self.button(
                                "timer-pause".into(),
                                self.locale
                                    .text(if data.paused { "wb-resume" } else { "wb-pause" })
                                    .into(),
                                true,
                                false,
                                Intent::Core(if data.paused {
                                    Command::ResumeTimer
                                } else {
                                    Command::PauseTimer
                                }),
                                p,
                            )
                            .min_w(px(self.ui_text_size(84.))),
                        )
                        .child(self.button(
                            "timer-reset".into(),
                            self.locale.text("wb-reset").into(),
                            true,
                            false,
                            Intent::Core(Command::ResetTimer),
                            p,
                        )),
                )
            })
            .into_any_element()
    }
    pub(super) fn session_icon(stop: bool, ink: u32) -> gpui::AnyElement {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let mut path = gpui::PathBuilder::fill();
                let points: &[(f32, f32)] = if stop {
                    &[(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8)]
                } else {
                    &[(0.24, 0.08), (0.90, 0.50), (0.24, 0.92)]
                };
                for (index, (x, y)) in points.iter().enumerate() {
                    let point = gpui::point(
                        bounds.origin.x + bounds.size.width * *x,
                        bounds.origin.y + bounds.size.height * *y,
                    );
                    if index == 0 {
                        path.move_to(point);
                    } else {
                        path.line_to(point);
                    }
                }
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(ink));
                }
            },
        )
        .size(px(theme::SESSION_ICON))
        .flex_shrink_0()
        .into_any_element()
    }

    /// Drawn menu chevron; points up while its menu is open.
    pub(super) fn chevron(open: bool, ink: u32, selector: String) -> gpui::AnyElement {
        let icon = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let (a, b) = if open { (0.68, 0.32) } else { (0.32, 0.68) };
                let points = [(0.15, a), (0.5, b), (0.85, a)];
                let mut path = gpui::PathBuilder::stroke(px(1.5));
                for (index, (x, y)) in points.iter().enumerate() {
                    let point = gpui::point(
                        bounds.origin.x + bounds.size.width * *x,
                        bounds.origin.y + bounds.size.height * *y,
                    );
                    if index == 0 {
                        path.move_to(point);
                    } else {
                        path.line_to(point);
                    }
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(ink));
                }
            },
        )
        .size(px(12.));
        div()
            .debug_selector(move || selector.clone())
            .size(px(12.))
            .flex_shrink_0()
            .child(icon)
            .into_any_element()
    }

    /// Drawn counter-clockwise arrow for Restart: a 270 degree polyline arc plus head.
    fn restart_icon(ink: u32) -> gpui::AnyElement {
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let at = |x: f32, y: f32| {
                    gpui::point(
                        bounds.origin.x + bounds.size.width * x,
                        bounds.origin.y + bounds.size.height * y,
                    )
                };
                let mut arc = gpui::PathBuilder::stroke(px(2.));
                // From the top, clockwise to the left side; the head points back.
                for step in 0..=18 {
                    let angle = -std::f32::consts::FRAC_PI_2
                        + std::f32::consts::PI * 1.5 * step as f32 / 18.;
                    let point = at(0.5 + 0.36 * angle.cos(), 0.5 + 0.36 * angle.sin());
                    if step == 0 {
                        arc.move_to(point);
                    } else {
                        arc.line_to(point);
                    }
                }
                if let Ok(path) = arc.build() {
                    window.paint_path(path, rgb(ink));
                }
                let mut head = gpui::PathBuilder::fill();
                head.move_to(at(0.5, 0.0));
                head.line_to(at(0.5, 0.28));
                head.line_to(at(0.28, 0.14));
                head.close();
                if let Ok(path) = head.build() {
                    window.paint_path(path, rgb(ink));
                }
            },
        )
        .size(px(20.))
        .flex_shrink_0()
        .into_any_element()
    }

    /// Shared bottom-bar button face minimum height: strictly 44px at default font
    /// scale across all three states, expanding uniformly when UI font size grows so
    /// 2-line resumable labels and progress readouts never clip or skew row alignment.
    fn bottom_bar_face_height(&self, resumable: bool, has_steps: bool) -> f32 {
        let mut min_h = theme::CONTROL;
        let single_line = (self.ui_text_size(18.) + theme::SPACE_SM).ceil();
        min_h = min_h.max(single_line);
        if has_steps {
            let progress = (self.ui_text_size(32.) + theme::SPACE_SM).ceil();
            min_h = min_h.max(progress);
        }
        if resumable {
            let two_line =
                (self.ui_text_size(18.) + self.ui_text_size(16.) + theme::SPACE_SM).ceil();
            min_h = min_h.max(two_line);
        }
        min_h
    }

    /// Ready after an interrupted session: joined Resume (primary) and Restart
    /// segments in place of the single Start button.
    fn session_split(&self, time: &str, p: Palette, face_min_h: f32) -> gpui::AnyElement {
        use crate::shell::StartTimer;
        let l = self.locale;
        let enabled = self.data.start_reason.is_none() && !self.data.busy;
        let pending = self.data.workbench.pending_start;
        // Overlap the focus reservations so both rings stay fully visible.
        let reservation = theme::FOCUS_WIDTH + theme::FOCUS_GAP;
        let mut split = div()
            .id("session-start-split")
            .debug_selector(|| "session-start-split".into())
            .flex()
            .items_center()
            .flex_shrink_0();
        for (id, timer, kind) in [
            (
                "start-resume",
                StartTimer::Resume,
                theme::ButtonKind::Primary,
            ),
            (
                "start-restart",
                StartTimer::Restart,
                theme::ButtonKind::Navigation,
            ),
        ] {
            let resume = timer == StartTimer::Resume;
            let time_arg = [("time", time.to_string())];
            let (label, detail, accessible, intent, width) = if resume {
                (
                    l.text("resume").to_string(),
                    l.format("resume-detail", &time_arg),
                    l.format("resume-label", &time_arg),
                    Intent::Resume,
                    theme::SESSION_WIDTH,
                )
            } else {
                (
                    l.text("restart").to_string(),
                    l.text("restart-detail").to_string(),
                    l.text("restart-label").to_string(),
                    Intent::Start,
                    theme::RESTART_WIDTH,
                )
            };
            let label = if pending == Some(timer) {
                l.text("preparing").to_string()
            } else {
                label
            };
            let style = p.button(kind, enabled, false, self.material.is_glass());
            let detail_ink = match (enabled, resume) {
                (true, true) => style.ink,
                (true, false) => p.muted,
                (false, _) => style.ink,
            };
            let radius = px(style.radius);
            let face_id = format!("{id}-face");
            let face_selector = face_id.clone();
            let face = div()
                .id(SharedString::from(face_id))
                .debug_selector(move || face_selector.clone())
                .min_h(px(face_min_h))
                .min_w(px(self.data.typography.size(width)))
                .px(px(theme::SPACE_MD))
                .py(px(theme::SPACE_XS))
                .flex()
                .items_center()
                .gap(px(theme::SPACE_SM))
                .relative()
                .bg(style.fill.color())
                .text_color(rgb(style.ink))
                .when(resume, |view| view.rounded_tl(radius).rounded_bl(radius))
                .when(!resume, |view| view.rounded_tr(radius).rounded_br(radius))
                .child(if resume {
                    Self::session_icon(false, style.ink)
                } else {
                    Self::restart_icon(style.ink)
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_size(px(self.data.typography.size(14.)))
                                .line_height(px(self.ui_text_size(18.)))
                                .whitespace_nowrap()
                                .child(label),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("{id}-detail")))
                                .debug_selector(move || format!("{id}-detail"))
                                .font_weight(gpui::FontWeight::NORMAL)
                                .text_size(px(self.data.typography.size(12.)))
                                .line_height(px(self.ui_text_size(16.)))
                                .whitespace_nowrap()
                                .text_color(rgb(detail_ink))
                                .child(detail),
                        ),
                )
                .when(enabled, |view| {
                    view.hover(move |state| state.bg(style.hover.color()))
                        .active(move |state| state.bg(style.pressed.color()).top(px(1.)))
                });
            split = split.child(
                self.activation_target(id.into(), accessible, enabled, intent, p)
                    .when(!resume, |view| view.ml(px(-reservation)))
                    .child(face),
            );
        }
        split.into_any_element()
    }

    /// Conservative single-row width estimate for bottom-bar controls, weighing
    /// full-width CJK glyphs and ASCII glyphs separately so DirectWrite Chinese
    /// labels never wrap into orphan rows when headless test glyphs would fit.
    fn estimate_label_px(text: &str, font_px: f32) -> f32 {
        text.chars()
            .map(|ch| {
                if ch.is_ascii() {
                    font_px * 0.62
                } else {
                    font_px * 1.02
                }
            })
            .sum()
    }

    fn bottom_bar_layout(
        &self,
        viewport_width: f32,
        presenting: bool,
        resumable: bool,
        has_steps: bool,
    ) -> (bool, bool) {
        if presenting {
            return (true, viewport_width < self.ui_text_size(1000.));
        }
        if !has_steps {
            return (false, viewport_width < self.ui_text_size(1000.));
        }
        let l = self.locale;
        let btn_font = self.data.typography.size(14.);
        let focus_x = (theme::FOCUS_WIDTH + theme::FOCUS_GAP) * 2.0;
        let start_w = if resumable {
            self.data.typography.size(theme::SESSION_WIDTH)
                + self.data.typography.size(theme::RESTART_WIDTH)
                + 12.0
        } else {
            let label = l.text(if self.data.busy { "preparing" } else { "start" });
            self.data.typography.size(theme::START_WIDTH).max(
                Self::estimate_label_px(label, btn_font)
                    + theme::SESSION_ICON
                    + theme::SPACE_SM
                    + theme::SPACE_LG * 2.0,
            ) + focus_x
        };
        let mode_label = l.text(super::start_mode::label(self.data.start_mode));
        let mode_w =
            Self::estimate_label_px(mode_label, btn_font) + theme::SPACE_MD * 2.0 + 20.0 + focus_x;
        let digits = self.data.workbench.progress_pages.1.to_string().len() as f32;
        let total_suffix = format!("/ {}", self.data.workbench.progress_pages.1);
        let progress_w = digits * self.ui_text_size(18.)
            + Self::estimate_label_px(&total_suffix, btn_font)
            + Self::estimate_label_px(&self.data.workbench.progress_step, btn_font)
            + theme::SPACE_MD * 2.0
            + 36.0
            + focus_x;
        let nav_w = Self::estimate_label_px(l.text("wb-previous"), btn_font)
            + Self::estimate_label_px(l.text("wb-next"), btn_font)
            + (theme::SPACE_MD * 2.0 + focus_x) * 2.0
            + progress_w
            + theme::SPACE_XS * 2.0;
        let return_w = self
            .data
            .workbench
            .return_label
            .as_deref()
            .map_or(0.0, |label| {
                Self::estimate_label_px(label, btn_font)
                    + theme::SPACE_MD * 2.0
                    + focus_x
                    + 1.0
                    + self.ui_text_size(36.)
                    + focus_x
                    + 2.0
                    + theme::SPACE_XS
            });
        let timed_w = if self.data.workbench.timed {
            let label = l.text(if self.data.workbench.autoplay_paused {
                "wb-auto-resume"
            } else {
                "wb-auto-pause"
            });
            Self::estimate_label_px(label, btn_font)
                + 16.0
                + theme::SPACE_MD * 2.0
                + focus_x
                + theme::SPACE_MD
        } else {
            0.0
        };
        let blank_w = Self::estimate_label_px(l.text("wb-black"), btn_font)
            + Self::estimate_label_px(l.text("wb-white"), btn_font)
            + (20.0 + theme::SPACE_SM + theme::SPACE_MD * 2.0 + focus_x) * 2.0
            + 2.0;
        let expanded_tools_w = ["wb-laser", "wb-pen", "wb-highlighter", "wb-eraser"]
            .into_iter()
            .map(|key| Self::estimate_label_px(l.text(key), btn_font))
            .sum::<f32>()
            + (8.0 + theme::SPACE_SM + theme::SPACE_MD * 2.0 + focus_x) * 4.0
            + 2.0
            + theme::SPACE_XS
            + Self::estimate_label_px(l.text("wb-clear"), btn_font)
            + theme::SPACE_LG * 2.0
            + focus_x;
        let collapsed_tools_w = Self::estimate_label_px(l.text("wb-laser"), btn_font)
            + Self::estimate_label_px(l.text("wb-drawing-tools"), btn_font)
            + (8.0 + theme::SPACE_SM + theme::SPACE_MD * 2.0 + focus_x) * 2.0
            + 20.0
            + 2.0;
        let chrome_and_gaps =
            20.0 + 24.0 + 2.0 + theme::SPACE_MD * 2.0 + theme::SPACE_XS * 2.0 + 16.0;
        let shared = start_w + mode_w + nav_w + return_w + timed_w + blank_w + chrome_and_gaps;
        let collapse_tools =
            self.data.utility_menu == Some(true) || viewport_width < shared + expanded_tools_w;
        let compact =
            collapse_tools && viewport_width < shared + collapsed_tools_w + self.ui_text_size(64.);
        (collapse_tools, compact)
    }

    pub(super) fn tools_panel(&self, p: Palette, window: &Window) -> gpui::AnyElement {
        let presenting = self.data.stage == SessionStage::Presenting;
        let has_steps = !self.data.workbench.steps.is_empty();
        let resumable = self
            .data
            .workbench
            .resumable
            .clone()
            .filter(|_| !presenting);
        let viewport_width = f32::from(window.viewport_size().width);
        let (collapse_tools, compact_bar) =
            self.bottom_bar_layout(viewport_width, presenting, resumable.is_some(), has_steps);
        let face_min_h = self.bottom_bar_face_height(resumable.is_some(), has_steps);
        let bar_button = |id: &str, label: String, enabled: bool, primary: bool, intent: Intent| {
            self.button_with_options(
                id.into(),
                label,
                ButtonOptions {
                    enabled,
                    primary,
                    min_h: face_min_h,
                    compact: compact_bar,
                },
                intent,
                p,
            )
        };
        let mut navigation = div()
            .id("session-navigation")
            .debug_selector(|| "session-navigation".into())
            .flex()
            .items_center()
            .flex_wrap()
            .max_w_full()
            .flex_shrink_0()
            .gap(px(theme::SPACE_XS));
        navigation = if let Some(time) = resumable {
            navigation.child(self.session_split(&time, p, face_min_h))
        } else {
            navigation.child(bar_button(
                if presenting { "stop" } else { "start" },
                self.locale
                    .text(if presenting {
                        "stop"
                    } else if self.data.busy {
                        "preparing"
                    } else {
                        "start"
                    })
                    .into(),
                presenting || (self.data.start_reason.is_none() && !self.data.busy),
                true,
                if presenting {
                    Intent::Stop
                } else {
                    Intent::Start
                },
            ))
        };
        if !presenting {
            navigation = navigation.child(
                bar_button(
                    "start-mode",
                    self.locale
                        .text(super::start_mode::label(self.data.start_mode))
                        .into(),
                    !self.data.busy,
                    false,
                    Intent::StartModeMenu,
                )
                .aria_label(
                    self.locale.format(
                        "start-mode-trigger",
                        &[(
                            "mode",
                            self.locale
                                .text(super::start_mode::label(self.data.start_mode))
                                .into(),
                        )],
                    ),
                ),
            );
        }
        if has_steps {
            let detail = self.data.workbench.progress.clone();
            let hover_bg = self.material.control_hover_bg(p);
            let pressed_bg = self.material.control_pressed_bg(p);
            let progress_pad = if compact_bar {
                theme::SPACE_SM
            } else {
                theme::SPACE_MD
            };
            let progress_gap = if compact_bar {
                theme::SPACE_XS
            } else {
                theme::SPACE_SM
            };
            let page_nav = div()
                .id("page-navigation")
                .debug_selector(|| "page-navigation".into())
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap(px(theme::SPACE_XS))
                .child(bar_button(
                    "previous",
                    self.locale.text("wb-previous").into(),
                    true,
                    false,
                    Intent::Previous,
                ))
                .child(
                    self.activation_target(
                        "workbench-progress".into(),
                        self.locale
                            .format("wb-jump-detail", &[("progress", detail.clone())]),
                        true,
                        Intent::Jump,
                        p,
                    )
                    .track_focus(
                        &self
                            .progress_focus
                            .clone()
                            .tab_stop(self.data.browser.is_none()),
                    )
                    .when(!self.progress_focus.is_focused(window), |view| {
                        view.tooltip(self.text_tooltip(detail.clone(), p))
                    })
                    .child(
                        div()
                            .id("workbench-progress-face")
                            .debug_selector(|| "workbench-progress-face".into())
                            .min_h(px(face_min_h))
                            .px(px(progress_pad))
                            .py(px(theme::SPACE_XS))
                            .flex()
                            .items_center()
                            .gap(px(progress_gap))
                            .relative()
                            .rounded(px(theme::CONTROL_RADIUS))
                            .bg(self.material.control_bg(p))
                            .text_size(px(self.data.typography.size(14.)))
                            .text_color(rgb(p.body))
                            .hover(move |style| style.bg(hover_bg))
                            .active(move |style| style.bg(pressed_bg).top(px(1.)))
                            .child(
                                div()
                                    .id("progress-current")
                                    .debug_selector(|| "progress-current".into())
                                    .font(self.data.typography.numeric_font())
                                    .text_size(px(self.ui_text_size(26.)))
                                    .line_height(px(self.ui_text_size(32.)))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(rgb(p.accent_text))
                                    .min_w(px(self.ui_text_size(
                                        self.data.workbench.progress_pages.1.to_string().len()
                                            as f32
                                            * 18.,
                                    )))
                                    .text_right()
                                    .child(self.data.workbench.progress_pages.0.to_string()),
                            )
                            .child(
                                div()
                                    .font(self.data.typography.numeric_font())
                                    .text_color(rgb(p.muted))
                                    .child(format!("/ {}", self.data.workbench.progress_pages.1)),
                            )
                            .when(!self.data.workbench.progress_step.is_empty(), |view| {
                                view.child(
                                    div()
                                        .text_color(rgb(p.muted))
                                        .child(self.data.workbench.progress_step.clone()),
                                )
                            })
                            .child(Self::chevron(false, p.muted, "progress-chevron".into())),
                    ),
                )
                .child(bar_button(
                    "next",
                    self.locale.text("wb-next").into(),
                    true,
                    false,
                    Intent::Next,
                ));
            navigation = navigation.child(page_nav);
        }
        if let Some(label) = &self.data.workbench.return_label {
            let enabled = !self.data.busy;
            let clear_label = self.locale.text("wb-return-clear").to_string();
            let clear_style = p.button(
                theme::ButtonKind::Segment,
                enabled,
                false,
                self.material.is_glass(),
            );
            let return_group = div()
                .id("return-position-group")
                .debug_selector(|| "return-position-group".into())
                .flex()
                .items_center()
                .flex_shrink_0()
                .rounded(px(theme::PANEL_RADIUS))
                .bg(self.material.control_bg(p))
                .border_1()
                .border_color(self.material.hairline_color(p))
                .child(bar_button(
                    "return-position",
                    label.clone(),
                    enabled,
                    false,
                    Intent::ReturnPosition,
                ))
                .child(
                    div()
                        .w(px(1.))
                        .h(px(18.))
                        .flex_shrink_0()
                        .bg(self.material.hairline_color(p)),
                )
                .child(
                    self.activation_target(
                        "clear-return-position".into(),
                        clear_label.clone(),
                        enabled,
                        Intent::ClearReturnPosition,
                        p,
                    )
                    .tooltip(self.text_tooltip(clear_label, p))
                    .rounded(px(clear_style.radius + theme::FOCUS_GAP))
                    .child(
                        div()
                            .id("clear-return-position-face")
                            .debug_selector(|| "clear-return-position-face".into())
                            .min_h(px(face_min_h))
                            .min_w(px(self.ui_text_size(36.)))
                            .px(px(theme::SPACE_SM))
                            .flex()
                            .items_center()
                            .justify_center()
                            .relative()
                            .rounded(px(clear_style.radius))
                            .text_size(px(self.data.typography.size(16.)))
                            .font_weight(gpui::FontWeight::NORMAL)
                            .text_color(rgb(clear_style.ink))
                            .when(enabled, |view| {
                                view.hover(move |state| state.bg(clear_style.hover.color()))
                                    .active(move |state| {
                                        state.bg(clear_style.pressed.color()).top(px(1.))
                                    })
                            })
                            .child("×"),
                    ),
                );
            navigation = navigation.child(return_group);
        }
        let strip_gap_x = if compact_bar {
            theme::SPACE_SM
        } else {
            theme::SPACE_MD
        };
        let mut strip = div()
            .id("workbench-controls")
            .debug_selector(|| "workbench-controls".into())
            .flex()
            .items_center()
            .flex_wrap()
            .gap_x(px(strip_gap_x))
            .gap_y(px(theme::SPACE_XS))
            .child(navigation)
            .when(self.data.workbench.timed, |view| {
                view.child(bar_button(
                    "automatic-playback",
                    self.locale
                        .text(if self.data.workbench.autoplay_paused {
                            "wb-auto-resume"
                        } else {
                            "wb-auto-pause"
                        })
                        .into(),
                    presenting && !self.data.busy,
                    false,
                    Intent::ToggleAutoplay,
                ))
            });
        if has_steps {
            let mut blanking = self
                .segmented(p)
                .id("blanking-group")
                .debug_selector(|| "blanking-group".into())
                .flex_shrink_0();
            for (id, label, intent) in [
                ("black", "wb-black", Intent::Black),
                ("white", "wb-white", Intent::White),
            ] {
                blanking = blanking.child(bar_button(
                    id,
                    self.locale.text(label).into(),
                    true,
                    false,
                    intent,
                ));
            }
            let mut tools = self
                .segmented(p)
                .id("tool-group")
                .debug_selector(|| "tool-group".into())
                .flex_shrink_0();
            for (id, label, tool) in [
                ("laser", "wb-laser", Tool::Laser),
                ("pen", "wb-pen", Tool::Pen),
                ("highlighter", "wb-highlighter", Tool::Highlighter),
                ("eraser", "wb-eraser", Tool::Eraser),
            ] {
                if collapse_tools && tool != Tool::Laser {
                    continue;
                }
                tools = tools.child(bar_button(
                    id,
                    self.locale.text(label).into(),
                    true,
                    self.data.workbench.tool == tool,
                    Intent::Tool(tool),
                ));
            }
            if collapse_tools {
                let drawing_active = matches!(
                    self.data.workbench.tool,
                    Tool::Pen | Tool::Highlighter | Tool::Eraser
                );
                tools = tools.child(bar_button(
                    "drawing-tools",
                    self.locale.text("wb-drawing-tools").into(),
                    !self.data.busy,
                    drawing_active,
                    Intent::PresenterMenu(true),
                ));
            }
            let stage_tools = div()
                .id("stage-tools")
                .debug_selector(|| "stage-tools".into())
                .flex()
                .items_center()
                .flex_wrap()
                .gap_x(px(strip_gap_x))
                .gap_y(px(theme::SPACE_XS))
                .child(blanking)
                .child(if collapse_tools {
                    tools.into_any_element()
                } else {
                    div()
                        .id("annotation-group")
                        .debug_selector(|| "annotation-group".into())
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(theme::SPACE_XS))
                        .child(tools)
                        .child(bar_button(
                            "clear-strokes",
                            self.locale.text("wb-clear").into(),
                            true,
                            false,
                            Intent::Core(Command::ClearStrokes),
                        ))
                        .into_any_element()
                });
            strip = strip.child(stage_tools);
        }
        self.material
            .panel(p)
            .id("presenter-bottom-bar")
            .debug_selector(|| "presenter-bottom-bar".into())
            .relative()
            .px(px(theme::SPACE_MD))
            .py(px(theme::SPACE_XS))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(theme::SPACE_XS))
            .child(strip)
            .when_some(
                if presenting {
                    None
                } else {
                    self.data.start_reason.clone()
                },
                |view, reason| {
                    let shortcut_enabled = !self.data.busy;
                    let shortcut_style = p.button(
                        theme::ButtonKind::Utility,
                        shortcut_enabled,
                        false,
                        self.material.is_glass(),
                    );
                    let shortcut_label = self.locale.text("displays").to_string();
                    let shortcut_tab_stop = shortcut_enabled
                        && self.data.utility_menu.is_none()
                        && self.data.browser.is_none()
                        && self.data.layout_menu.is_none()
                        && !self.data.start_menu;
                    view.child(
                        div()
                            .id("start-reason-row")
                            .debug_selector(|| "start-reason-row".into())
                            .pl(px(theme::SPACE_XS))
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(theme::SPACE_SM))
                            .child(
                                div()
                                    .id("start-reason")
                                    .debug_selector(|| "start-reason".into())
                                    .text_size(px(self.data.typography.size(12.)))
                                    .text_color(rgb(p.muted))
                                    .child(reason),
                            )
                            .when(self.data.start_needs_displays, |row| {
                                row.child(
                                    self.activation_target(
                                        "bottom-bar-displays-shortcut".into(),
                                        shortcut_label.clone(),
                                        shortcut_enabled,
                                        Intent::Displays,
                                        p,
                                    )
                                    .track_focus(
                                        &self
                                            .displays_shortcut_focus
                                            .clone()
                                            .tab_stop(shortcut_tab_stop),
                                    )
                                    .rounded(px(theme::CONTROL_RADIUS + theme::FOCUS_GAP))
                                    .child(
                                        div()
                                            .id("bottom-bar-displays-shortcut-face")
                                            .debug_selector(|| {
                                                "bottom-bar-displays-shortcut-face".into()
                                            })
                                            .min_h(px(theme::SPACE_XXL))
                                            .px(px(theme::SPACE_MD))
                                            .py(px(theme::SPACE_XS))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .relative()
                                            .rounded(px(theme::CONTROL_RADIUS))
                                            .bg(shortcut_style.fill.color())
                                            .border_1()
                                            .border_color(self.material.control_edge_color(p))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_size(px(self.data.typography.size(12.)))
                                            .text_color(rgb(p.accent_text))
                                            .when(shortcut_enabled, |face| {
                                                face.hover(move |state| {
                                                    state.bg(shortcut_style.hover.color())
                                                })
                                                .active(move |state| {
                                                    state
                                                        .bg(shortcut_style.pressed.color())
                                                        .top(px(1.))
                                                })
                                            })
                                            .child(shortcut_label),
                                    ),
                                )
                            }),
                    )
                },
            )
            .when(
                self.progress_focus.is_focused(window) && has_steps,
                |view| {
                    view.child(
                        self.material
                            .floating(p)
                            .id("progress-detail")
                            .debug_selector(|| "progress-detail".into())
                            .absolute()
                            .bottom(gpui::relative(1.))
                            .left(px(theme::SPACE_LG))
                            .max_w_full()
                            .p(px(theme::SPACE_MD))
                            .text_size(px(self.data.typography.size(12.)))
                            .text_color(rgb(p.muted))
                            .child(self.data.workbench.progress.clone()),
                    )
                },
            )
            .into_any_element()
    }
    /// Completed left click only. Keyboard activation is not a page turn.
    fn advance_on_click(&self, event: &gpui::ClickEvent, cx: &mut gpui::App) {
        if let gpui::ClickEvent::Mouse(event) = event
            && event.down.button == MouseButton::Left
            && event.up.button == MouseButton::Left
        {
            actions::dispatch(&self.shell, Intent::Next, cx);
        }
    }
    /// One caption style for every workbench pane label.
    fn pane_caption(&self, key: &'static str, p: Palette) -> gpui::Div {
        div()
            .flex_shrink_0()
            .px(px(8.))
            .pt(px(4.))
            .pb(px(4.))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_size(px(self.data.typography.size(12.)))
            .text_color(rgb(p.muted))
            .child(self.locale.text(key))
    }
    /// An 8px drag target between workbench panes. Remains transparent at rest
    /// so adjacent L1 panel borders never form triple lines, revealing an accent
    /// grip on hover or active drag.
    fn hairline_split(
        &self,
        id: &'static str,
        layout: WorkbenchLayout,
        axis: super::SplitAxis,
        can_drag: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let column = axis == super::SplitAxis::Column;
        let dragging = self.split_drag == Some((layout, axis));
        div()
            .id(id)
            .debug_selector(move || id.into())
            .group(id)
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .when(column, |view| view.w(px(8.)).h_full())
            .when(!column, |view| view.flex_col().h(px(8.)).w_full())
            // Standard reserves 6px for its splitter. Extend its hit area
            // one pixel into each adjacent gap without moving the panes.
            .when(layout == WorkbenchLayout::Standard, |view| {
                if column {
                    view.mx(px(-1.))
                } else {
                    view.my(px(-1.))
                }
            })
            .when(can_drag && column, |view| view.cursor_col_resize())
            .when(can_drag && !column, |view| view.cursor_row_resize())
            .child(
                div()
                    .when(dragging, |view| {
                        view.debug_selector(move || format!("{id}-active"))
                    })
                    .rounded_full()
                    .when(column, |view| {
                        view.w(px(2.))
                            .when(dragging, |view| view.h_full())
                            .when(!dragging, |view| view.h(px(36.)))
                    })
                    .when(!column, |view| {
                        view.h(px(2.))
                            .when(dragging, |view| view.w_full())
                            .when(!dragging, |view| view.w(px(36.)))
                    })
                    .bg(if dragging {
                        gpui::Hsla::from(rgb(p.focus))
                    } else {
                        gpui::transparent_black()
                    })
                    .when(can_drag, |view| {
                        view.group_hover(id, move |style| style.bg(rgb(p.focus)))
                    }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    if can_drag {
                        this.split_drag = Some((layout, axis));
                        cx.notify();
                    }
                }),
            )
    }

    fn auxiliary_mode_button(
        &self,
        id: &'static str,
        label_key: &'static str,
        selected: bool,
        mode: AuxiliaryMode,
        p: Palette,
    ) -> gpui::AnyElement {
        let enabled = !self.data.busy;
        let label = self.locale.text(label_key);
        let hover_bg = self.material.control_hover_bg(p);
        let pressed_bg = self.material.control_pressed_bg(p);
        self.activation_target(
            id.into(),
            label.into(),
            enabled,
            Intent::AuxiliaryMode(mode),
            p,
        )
        .aria_selected(selected)
        .flex_shrink_0()
        .child(
            div()
                .id(SharedString::from(format!("{id}-face")))
                .px(px(theme::SPACE_SM))
                .py(px(theme::SPACE_XS))
                .min_h(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(theme::CONTROL_RADIUS))
                .bg(if selected {
                    gpui::Hsla::from(rgb(p.segment))
                } else {
                    gpui::transparent_black()
                })
                .font_weight(if selected {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_size(px(self.data.typography.size(12.)))
                .text_color(rgb(if selected { p.ink } else { p.muted }))
                .when(enabled && !selected, |view| {
                    view.hover(move |s| s.bg(hover_bg))
                        .active(move |s| s.bg(pressed_bg))
                })
                .child(label),
        )
        .into_any_element()
    }

    fn auxiliary_pane(&self, p: Palette) -> Option<gpui::AnyElement> {
        let view = self.data.workbench.auxiliary_view;
        if view == AuxiliaryView::None {
            return None;
        }
        let l = self.locale;
        let is_directory = view == AuxiliaryView::Directory;
        let header_title = l.text(if is_directory {
            "wb-aux-directory"
        } else {
            "wb-aux-lookahead"
        });
        let mut header = div()
            .id("aux-header")
            .debug_selector(|| "aux-header".into())
            .flex_shrink_0()
            .w_full()
            .px(px(theme::SPACE_XS))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(theme::SPACE_SM))
            .child(
                div()
                    .id("aux-caption")
                    .debug_selector(|| "aux-caption".into())
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_size(px(self.data.typography.size(12.)))
                    .text_color(rgb(p.muted))
                    .child(header_title),
            );
        if self.data.workbench.can_switch_auxiliary {
            header = header.child(
                div()
                    .id("aux-mode-switch")
                    .debug_selector(|| "aux-mode-switch".into())
                    .aria_label(l.text("wb-aux-mode-label"))
                    .flex_shrink_0()
                    .p(px(theme::SPACE_XS))
                    .rounded(px(theme::PANEL_RADIUS))
                    .border_1()
                    .border_color(self.material.hairline_color(p))
                    .bg(self.material.control_bg(p))
                    .flex()
                    .items_center()
                    .gap(px(theme::SPACE_XS))
                    .child(self.auxiliary_mode_button(
                        "aux-mode-directory",
                        "wb-aux-mode-directory",
                        is_directory,
                        AuxiliaryMode::Directory,
                        p,
                    ))
                    .child(self.auxiliary_mode_button(
                        "aux-mode-lookahead",
                        "wb-aux-mode-lookahead",
                        !is_directory,
                        AuxiliaryMode::Lookahead,
                        p,
                    )),
            );
        }

        match view {
            AuxiliaryView::None => None,
            AuxiliaryView::Directory => {
                let no_popup = self.data.utility_menu.is_none()
                    && self.data.browser.is_none()
                    && self.data.layout_menu.is_none()
                    && !self.data.start_menu;
                let hover_bg = self.material.control_hover_bg(p);
                let pressed_bg = self.material.control_pressed_bg(p);
                let selection_bg = p
                    .selection
                    .resolve(p.sheet_solid, self.material.is_glass())
                    .color();
                let generation = self.data.workbench.generation;
                let mut rows = div().w_full().flex().flex_col().gap(px(theme::SPACE_XS));
                for (index, entry) in self.data.workbench.outline.iter().enumerate() {
                    let title = entry.title.clone().unwrap_or_else(|| {
                        l.format(
                            "pb-outline-untitled",
                            &[("number", (index + 1).to_string())],
                        )
                    });
                    let current = self.data.workbench.current_outline == Some(entry.id);
                    let reason = entry.issue.map(|issue| {
                        l.text(match issue {
                            ferrostage_document::OutlineIssue::Notes => "pb-notes-page",
                            ferrostage_document::OutlineIssue::Unavailable => {
                                "pb-outline-unavailable"
                            }
                            ferrostage_document::OutlineIssue::External => "pb-outline-external",
                        })
                    });
                    let enabled = !self.data.busy
                        && entry.issue.is_none()
                        && entry.page.is_some()
                        && entry.content_number.is_some();
                    let detail = if let Some(reason) = reason {
                        reason.to_owned()
                    } else if let (Some(content), Some(page)) = (entry.content_number, entry.page) {
                        l.format(
                            "pb-outline-pages",
                            &[
                                ("content", content.to_string()),
                                ("page", (page.0 + 1).to_string()),
                            ],
                        )
                    } else {
                        l.text("pb-outline-unavailable").to_owned()
                    };
                    let aria_label = format!(
                        "{title} · {detail}{}",
                        if current {
                            format!(" · {}", l.text("pb-outline-current"))
                        } else {
                            String::new()
                        }
                    );
                    let mut row_target = self
                        .activation_target(
                            format!("aux-outline-{}", entry.id),
                            aria_label,
                            enabled,
                            Intent::AuxiliaryOutlineJump {
                                generation,
                                entry_id: entry.id,
                            },
                            p,
                        )
                        .aria_selected(current)
                        .flex_shrink_0();
                    if let (Some(focus), Some(reveal)) = (
                        self.aux_outline_focus.get(index),
                        self.aux_outline_reveals.get(index),
                    ) {
                        row_target = row_target
                            .track_focus(&focus.clone().tab_stop(enabled && no_popup))
                            .child(reveal.measure());
                    }
                    let row_face = div()
                        .id(SharedString::from(format!("aux-outline-face-{}", entry.id)))
                        .w_full()
                        .min_w_0()
                        .min_h(px(32.))
                        .relative()
                        .pl(px(if entry.depth == 2 {
                            theme::SPACE_XL
                        } else {
                            theme::SPACE_MD
                        }))
                        .pr(px(theme::SPACE_SM))
                        .py(px(theme::SPACE_XS))
                        .flex()
                        .items_center()
                        .gap(px(theme::SPACE_SM))
                        .rounded(px(theme::CONTROL_RADIUS))
                        .bg(if current {
                            gpui::Hsla::from(selection_bg)
                        } else {
                            gpui::transparent_black()
                        })
                        .when(enabled, |view| {
                            view.hover(move |s| s.bg(hover_bg))
                                .active(move |s| s.bg(pressed_bg))
                        })
                        .when(current, |view| {
                            view.child(
                                div()
                                    .id(SharedString::from(format!(
                                        "aux-outline-active-{}",
                                        entry.id
                                    )))
                                    .debug_selector(move || {
                                        format!("aux-outline-active-{}", entry.id)
                                    })
                                    .absolute()
                                    .left(px(theme::SPACE_XS))
                                    .top(px(theme::SPACE_XS))
                                    .bottom(px(theme::SPACE_XS))
                                    .w(px(3.))
                                    .rounded_full()
                                    .bg(rgb(p.accent)),
                            )
                        })
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(theme::SPACE_XS))
                                .child(
                                    div()
                                        .id(SharedString::from(format!(
                                            "aux-outline-title-{}",
                                            entry.id
                                        )))
                                        .debug_selector(move || {
                                            format!("aux-outline-title-{}", entry.id)
                                        })
                                        .whitespace_normal()
                                        .text_size(px(self.data.typography.size(13.)))
                                        .font_weight(if entry.depth == 1 || current {
                                            gpui::FontWeight::SEMIBOLD
                                        } else {
                                            gpui::FontWeight::NORMAL
                                        })
                                        .text_color(rgb(if reason.is_some() {
                                            p.muted
                                        } else if current {
                                            p.ink
                                        } else {
                                            p.body
                                        }))
                                        .child(title),
                                )
                                .when_some(reason, |view, reason_text| {
                                    view.child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "aux-outline-reason-{}",
                                                entry.id
                                            )))
                                            .debug_selector(move || {
                                                format!("aux-outline-reason-{}", entry.id)
                                            })
                                            .whitespace_normal()
                                            .text_size(px(self.data.typography.size(12.)))
                                            .text_color(rgb(p.muted))
                                            .child(reason_text),
                                    )
                                }),
                        )
                        .when_some(
                            reason.is_none().then_some(entry.content_number).flatten(),
                            |view, content| {
                                view.child(
                                    div()
                                        .flex_shrink_0()
                                        .font(self.data.typography.numeric_font())
                                        .text_size(px(self.data.typography.size(12.)))
                                        .font_weight(if current {
                                            gpui::FontWeight::SEMIBOLD
                                        } else {
                                            gpui::FontWeight::NORMAL
                                        })
                                        .text_color(rgb(if current {
                                            p.accent_text
                                        } else {
                                            p.muted
                                        }))
                                        .child(content.to_string()),
                                )
                            },
                        );
                    rows = rows.child(row_target.child(row_face));
                }

                Some(
                    self.material
                        .panel(p)
                        .id("aux-pane")
                        .debug_selector(|| "aux-pane".into())
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .overflow_hidden()
                        .px(px(theme::SPACE_XS))
                        .py(px(theme::SPACE_XS))
                        .flex()
                        .flex_col()
                        .gap(px(theme::SPACE_XS))
                        .child(header)
                        .when(self.data.workbench.outline_partial, |view| {
                            view.child(
                                div()
                                    .id("aux-outline-partial")
                                    .debug_selector(|| "aux-outline-partial".into())
                                    .flex_shrink_0()
                                    .px(px(theme::SPACE_XS))
                                    .text_size(px(self.data.typography.size(12.)))
                                    .text_color(rgb(p.warning))
                                    .child(l.text("pb-outline-partial")),
                            )
                        })
                        .child(
                            div()
                                .id("aux-outline-list")
                                .debug_selector(|| "aux-outline-list".into())
                                .flex_1()
                                .min_h_0()
                                .w_full()
                                .overflow_y_scroll()
                                .track_scroll(&self.aux_outline_scroll)
                                .child(rows),
                        )
                        .into_any_element(),
                )
            }
            AuxiliaryView::Lookahead(_) => Some(
                self.material
                    .panel(p)
                    .id("aux-pane")
                    .debug_selector(|| "aux-pane".into())
                    .w_full()
                    .flex_shrink_1()
                    .min_h_0()
                    .max_h(gpui::relative(0.48))
                    .overflow_hidden()
                    .px(px(theme::SPACE_XS))
                    .py(px(theme::SPACE_XS))
                    .flex()
                    .flex_col()
                    .gap(px(theme::SPACE_XS))
                    .child(header)
                    .child(
                        div()
                            .id("aux-lookahead-frame")
                            .debug_selector(|| "aux-lookahead-frame".into())
                            .w_full()
                            .min_h_0()
                            .flex_shrink_1()
                            .aspect_ratio(self.data.workbench.lookahead_aspect)
                            .rounded(px(theme::WELL_RADIUS))
                            .overflow_hidden()
                            .child(self.picture(Surface::Lookahead, false)),
                    )
                    .into_any_element(),
            ),
        }
    }
    pub(super) fn workbench_panel(
        &mut self,
        p: Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let settings = &self.data.workbench.settings;
        let previews = self.data.workbench.layout == WorkbenchLayout::Previews;
        let ratio = if previews {
            self.data.workbench.previews_ratio
        } else {
            settings.next_slide_ratio
        } as f32;
        let notes = settings.effective_notes_ratio() as f32;
        let notes_width = settings.effective_notes_first_notes_ratio() as f32;
        let current_share = settings.effective_notes_first_current_ratio() as f32;
        let stacked = window.viewport_size().width < px(800.);
        // Narrow windows always stack in the standard order.
        let layout = self.visible_workbench_layout(window);
        let mut note_panel = div()
            .id("notes-content")
            .debug_selector(|| "notes-content".into())
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                this.advance_on_click(event, cx);
            }))
            .w_full()
            .min_h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(8.))
            .rounded(px(theme::WELL_RADIUS))
            .bg(self.material.well_bg(p));
        if self.data.workbench.note_aspects.is_empty() {
            let has_notes = self.data.workbench.has_current_notes;
            note_panel = note_panel.child(
                div()
                    .debug_selector(move || {
                        if has_notes {
                            "notes-loading"
                        } else {
                            "notes-empty"
                        }
                        .into()
                    })
                    .text_color(rgb(p.muted))
                    .child(self.locale.text(if has_notes {
                        "wb-rendering"
                    } else {
                        "wb-no-notes"
                    })),
            );
        }
        for &(index, aspect) in &self.data.workbench.note_aspects {
            note_panel = note_panel.child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .aspect_ratio(aspect)
                    .child(self.picture(Surface::Notes(index), false)),
            );
        }
        if self
            .data
            .workbench
            .failed_surfaces
            .iter()
            .any(|surface| matches!(surface, Surface::Notes(_)))
        {
            note_panel = note_panel.child(
                div()
                    .debug_selector(|| "notes-render-failed".into())
                    .text_color(rgb(p.error))
                    .child(self.locale.text("wb-render-failed")),
            );
        }
        let can_drag = (previews || self.data.workbench.writable) && !self.data.busy;
        let split_bounds = Rc::new(Cell::new(gpui::Bounds::<gpui::Pixels>::default()));
        let next_bounds = Rc::new(Cell::new(gpui::Bounds::<gpui::Pixels>::default()));
        let split_measure = split_bounds.clone();
        let next_measure = next_bounds.clone();
        let content = div()
            .id("workbench-splits")
            .debug_selector(|| "workbench-splits".into())
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .when(stacked, |view| view.flex_col().gap(px(theme::SPACE_SM)))
            .when(!stacked && layout == WorkbenchLayout::Standard, |view| {
                view.gap(px(6.))
            })
            .on_mouse_move(
                cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                    if event.pressed_button != Some(MouseButton::Left) {
                        return;
                    }
                    let Some((layout, axis)) = this.split_drag else {
                        return;
                    };
                    let bounds = split_bounds.get();
                    let column = next_bounds.get();
                    let (mut primary, mut secondary) = this.split_ratios(layout);
                    match (layout, axis) {
                        (WorkbenchLayout::Previews, _) => {
                            primary = (1.
                                - (event.position.x - bounds.origin.x) / bounds.size.width)
                                .clamp((240. / f32::from(bounds.size.width)).max(0.15), 0.65)
                                as f64;
                        }
                        (WorkbenchLayout::Standard, super::SplitAxis::Column) => {
                            primary = (1.
                                - (event.position.x - bounds.origin.x) / bounds.size.width)
                                .clamp(0.15, 0.65) as f64;
                        }
                        (WorkbenchLayout::Standard, super::SplitAxis::Row) => {
                            // The divider's center includes its 6px bar and
                            // adjacent 4px gaps; only pane heights own the ratio.
                            secondary = (1.
                                - ((event.position.y - column.origin.y - px(7.))
                                    / (column.size.height - px(14.)).max(px(1.))))
                            .clamp(0.55, 0.8) as f64;
                        }
                        (WorkbenchLayout::NotesFirst, super::SplitAxis::Column) => {
                            // Notes width is relative to the row; the 8px
                            // divider is centred 4px after it.
                            primary = ((event.position.x - bounds.origin.x - px(4.))
                                / bounds.size.width.max(px(1.)))
                            .clamp(0.4, 0.7) as f64;
                        }
                        (WorkbenchLayout::NotesFirst, super::SplitAxis::Row) => {
                            // Panes share the column height minus the 8px divider.
                            secondary = ((event.position.y - column.origin.y - px(4.))
                                / (column.size.height - px(8.)).max(px(1.)))
                            .clamp(0.5, 0.8) as f64;
                        }
                    }
                    actions::dispatch(
                        &this.shell,
                        Intent::Split {
                            layout,
                            primary,
                            secondary,
                            save: false,
                        },
                        cx,
                    );
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.finish_split(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.finish_split(cx)),
            )
            .child(
                canvas(
                    move |bounds, _, _| split_measure.set(bounds),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            );
        let content = if layout == WorkbenchLayout::NotesFirst {
            content
                .child(
                    self.material
                        .panel(p)
                        .id("notes-panel")
                        .debug_selector(|| "notes-panel".into())
                        .w(gpui::relative(notes_width))
                        .h_full()
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex_1()
                                .min_h_0()
                                .w_full()
                                .rounded(px(theme::PANEL_RADIUS))
                                .overflow_hidden()
                                .px(px(4.))
                                .flex()
                                .flex_col()
                                .child(self.pane_caption("wb-notes", p))
                                .child(
                                    div()
                                        .id("notes-scroll")
                                        .flex_1()
                                        .min_h_0()
                                        .w_full()
                                        .overflow_y_scroll()
                                        .pb(px(4.))
                                        .flex()
                                        .flex_col()
                                        .child(note_panel),
                                ),
                        ),
                )
                .child(self.hairline_split(
                    "column-split",
                    layout,
                    super::SplitAxis::Column,
                    can_drag,
                    p,
                    cx,
                ))
                .child(
                    div()
                        .id("previews-column")
                        .debug_selector(|| "previews-column".into())
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .flex_col()
                        .child(
                            canvas(
                                move |bounds, _, _| next_measure.set(bounds),
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .size_full(),
                        )
                        .child(
                            self.material
                                .panel(p)
                                .id("current-pane")
                                .debug_selector(|| "current-pane".into())
                                .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                                    this.advance_on_click(event, cx);
                                }))
                                .flex_grow(current_share)
                                .flex_shrink(1.)
                                .flex_basis(gpui::relative(0.))
                                .min_h_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_h_0()
                                        .w_full()
                                        .rounded(px(theme::PANEL_RADIUS))
                                        .overflow_hidden()
                                        .px(px(4.))
                                        .flex()
                                        .flex_col()
                                        .child(self.pane_caption("wb-current-slide", p))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_h_0()
                                                .mb(px(4.))
                                                .child(self.picture(Surface::Current, true)),
                                        ),
                                ),
                        )
                        .child(self.hairline_split(
                            "row-split",
                            layout,
                            super::SplitAxis::Row,
                            can_drag,
                            p,
                            cx,
                        ))
                        .child(
                            self.material
                                .panel(p)
                                .id("next-pane")
                                .debug_selector(|| "next-pane".into())
                                .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                                    this.advance_on_click(event, cx);
                                }))
                                .flex_grow(1. - current_share)
                                .flex_shrink(1.)
                                .flex_basis(gpui::relative(0.))
                                .min_h_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_h_0()
                                        .w_full()
                                        .rounded(px(theme::PANEL_RADIUS))
                                        .overflow_hidden()
                                        .px(px(4.))
                                        .flex()
                                        .flex_col()
                                        .child(self.pane_caption("wb-next-slide", p))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_h_0()
                                                .mb(px(4.))
                                                .child(self.picture(Surface::Next, false)),
                                        ),
                                ),
                        ),
                )
        } else {
            content
                .child(
                    self.material
                        .panel(p)
                        .id("current-pane")
                        .debug_selector(|| "current-pane".into())
                        .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                            this.advance_on_click(event, cx);
                        }))
                        .when(!stacked && !previews, |view| {
                            view.w(gpui::relative(1. - ratio)).h_full()
                        })
                        .when(!stacked && previews, |view| {
                            view.flex_grow(1. - ratio)
                                .flex_basis(gpui::relative(0.))
                                .min_w_0()
                                .h_full()
                        })
                        .when(stacked, |view| view.w_full().flex_1().min_h_0())
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex_1()
                                .min_h_0()
                                .w_full()
                                .rounded(px(theme::PANEL_RADIUS))
                                .overflow_hidden()
                                .px(px(4.))
                                .when(!previews, |view| view.py(px(4.)))
                                .flex()
                                .flex_col()
                                .when(previews, |view| {
                                    view.child(self.pane_caption("wb-current-slide", p)).child(
                                        div()
                                            .flex_1()
                                            .min_h_0()
                                            .mb(px(4.))
                                            .child(self.picture(Surface::Current, true)),
                                    )
                                })
                                .when(!previews, |view| {
                                    view.child(self.picture(Surface::Current, true))
                                }),
                        ),
                )
                .when(!stacked, |view| {
                    view.child(self.hairline_split(
                        "horizontal-split",
                        layout,
                        super::SplitAxis::Column,
                        can_drag,
                        p,
                        cx,
                    ))
                })
                .child({
                    let mut right_column = div()
                        .id("next-notes-pane")
                        .debug_selector(|| "next-notes-pane".into())
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .when(previews && !stacked, |view| {
                            view.flex_grow(ratio)
                                .flex_basis(gpui::relative(0.))
                                .min_w(px(240.))
                        })
                        .when(!stacked, |view| view.h_full())
                        .when(stacked, |view| view.w_full().flex_1().min_h_0())
                        .flex()
                        .flex_col()
                        .gap(px(if previews { theme::SPACE_SM } else { 4. }))
                        .child(
                            canvas(
                                move |bounds, _, _| next_measure.set(bounds),
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .size_full(),
                        );
                    if previews {
                        let has_aux = self.data.workbench.auxiliary_view != AuxiliaryView::None;
                        let has_next = self.data.workbench.has_next;
                        let next_card = self
                            .material
                            .panel(p)
                            .id("next-pane")
                            .debug_selector(|| "next-pane".into())
                            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                                this.advance_on_click(event, cx);
                            }))
                            .w_full()
                            .flex_shrink_0()
                            .when(has_next, |view| {
                                view.max_h(gpui::relative(if has_aux { 0.48 } else { 0.65 }))
                            })
                            .overflow_hidden()
                            .px(px(theme::SPACE_XS))
                            .py(px(theme::SPACE_XS))
                            .flex()
                            .flex_col()
                            .gap(px(theme::SPACE_XS))
                            .child(
                                div()
                                    .id("next-caption")
                                    .debug_selector(|| "next-caption".into())
                                    .flex_shrink_0()
                                    .px(px(theme::SPACE_XS))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_size(px(self.data.typography.size(12.)))
                                    .text_color(rgb(p.muted))
                                    .child(self.locale.text("wb-next-slide")),
                            )
                            .when(has_next, |view| {
                                view.child(
                                    div()
                                        .id("next-frame")
                                        .debug_selector(|| "next-frame".into())
                                        .w_full()
                                        .min_h_0()
                                        .flex_shrink_1()
                                        .aspect_ratio(self.data.workbench.next_aspect)
                                        .rounded(px(theme::WELL_RADIUS))
                                        .overflow_hidden()
                                        .child(self.picture(Surface::Next, false)),
                                )
                            })
                            .when(!has_next, |view| {
                                view.child(
                                    div()
                                        .id("next-end")
                                        .debug_selector(|| "next-end".into())
                                        .w_full()
                                        .py(px(theme::SPACE_LG))
                                        .px(px(theme::SPACE_SM))
                                        .rounded(px(theme::WELL_RADIUS))
                                        .bg(self.material.well_bg(p))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(self.data.typography.size(12.)))
                                        .text_color(rgb(p.muted))
                                        .child(self.locale.text("wb-end")),
                                )
                            });
                        right_column = right_column
                            .child(next_card)
                            .when_some(self.auxiliary_pane(p), |view, aux| view.child(aux));
                    } else {
                        right_column = right_column
                            .child(
                                self.material
                                    .panel(p)
                                    .id("next-pane")
                                    .debug_selector(|| "next-pane".into())
                                    .on_click(cx.listener(
                                        |this, event: &gpui::ClickEvent, _, cx| {
                                            this.advance_on_click(event, cx);
                                        },
                                    ))
                                    .flex_grow((1. - notes).max(0.15))
                                    .flex_shrink(1.)
                                    .flex_basis(gpui::relative(0.))
                                    .min_h_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_h_0()
                                            .w_full()
                                            .rounded(px(theme::PANEL_RADIUS))
                                            .overflow_hidden()
                                            .px(px(4.))
                                            .flex()
                                            .flex_col()
                                            .child(self.pane_caption("wb-next-slide", p))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_h_0()
                                                    .mb(px(4.))
                                                    .child(self.picture(Surface::Next, false)),
                                            ),
                                    ),
                            )
                            .child(self.hairline_split(
                                "vertical-split",
                                layout,
                                super::SplitAxis::Row,
                                can_drag,
                                p,
                                cx,
                            ))
                            .child(
                                self.material
                                    .panel(p)
                                    .id("notes-panel")
                                    .debug_selector(|| "notes-panel".into())
                                    .flex_grow(notes)
                                    .flex_shrink(1.)
                                    .flex_basis(gpui::relative(0.))
                                    .min_h_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_h_0()
                                            .w_full()
                                            .rounded(px(theme::PANEL_RADIUS))
                                            .overflow_hidden()
                                            .px(px(4.))
                                            .flex()
                                            .flex_col()
                                            .child(self.pane_caption("wb-notes", p))
                                            .child(
                                                div()
                                                    .id("notes-scroll")
                                                    .flex_1()
                                                    .min_h_0()
                                                    .w_full()
                                                    .overflow_y_scroll()
                                                    .pb(px(4.))
                                                    .flex()
                                                    .flex_col()
                                                    .child(note_panel),
                                            ),
                                    ),
                            );
                    }
                    right_column
                })
        };
        let mut view = div()
            .id("workbench")
            .debug_selector(|| "workbench".into())
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(content);
        for slot in &self.data.workbench.slots {
            let action = if slot.active && !slot.paused {
                self.locale.text("media-pause")
            } else {
                self.locale.text("media-play")
            };
            let title = format!(
                "{} {} · {} / {} s",
                action,
                slot.id + 1,
                slot.progress.0 / 1000,
                slot.progress.1 / 1000
            );
            let mut row = self
                .material
                .panel(p)
                .flex()
                .items_center()
                .gap(px(8.))
                .pr(px(12.))
                .child(self.button(
                    format!("media-slot-{}", slot.id),
                    title,
                    self.data.stage == ferrostage_core::SessionStage::Presenting
                        && self.data.workbench.overlay.blank_mode.is_none(),
                    slot.active,
                    Intent::Media(slot.id),
                    p,
                ));
            if let Some(error) = slot.error {
                let key = match error {
                    ferrostage_media::MediaError::RuntimeUnavailable => "media-runtime-missing",
                    ferrostage_media::MediaError::SourceUnavailable => "media-source-missing",
                    ferrostage_media::MediaError::Limit => "media-limit",
                    _ => "media-failed",
                };
                row = row.child(self.locale.text(key));
            }
            view = view.child(row);
        }
        if let Some(debug) = &self.data.workbench.debug {
            view = view.child(self.material.panel(p).px(px(12.)).py(px(4.)).child(format!(
                "{debug} · GPU managed {} bytes · UI paint {:.2} ms",
                self.textures.borrow().bytes(),
                self.paint_ms.get()
            )));
        }
        view.into_any_element()
    }
    fn finish_split(&mut self, cx: &mut Context<Self>) {
        if let Some((layout, _)) = self.split_drag.take() {
            let (primary, secondary) = self.split_ratios(layout);
            actions::dispatch(
                &self.shell,
                Intent::Split {
                    layout,
                    primary,
                    secondary,
                    save: true,
                },
                cx,
            );
        }
    }

    pub(super) fn visible_workbench_layout(&self, window: &Window) -> WorkbenchLayout {
        match self.data.workbench.layout {
            WorkbenchLayout::Previews => WorkbenchLayout::Previews,
            _ if window.viewport_size().width < px(800.) => WorkbenchLayout::Standard,
            layout => layout,
        }
    }

    fn split_ratios(&self, layout: WorkbenchLayout) -> (f64, f64) {
        if layout == WorkbenchLayout::Previews {
            (self.data.workbench.previews_ratio, 0.)
        } else {
            layout.ratios(&self.data.workbench.settings)
        }
    }
}

#[cfg(all(test, feature = "test-support"))]
pub(crate) struct PreferencesProbe {
    pub layout: ferrostage_settings::PresenterSettings,
    pub pointer: ferrostage_settings::PointerSettings,
    pub timer: String,
    pub warning: u8,
    pub clock: bool,
    pub debug: bool,
}
#[cfg(all(test, feature = "test-support"))]
impl Presenter {
    pub(crate) fn has_texture(&self, surface: Surface) -> bool {
        self.textures.borrow().frame(surface).is_some()
    }

    pub(crate) fn focus_aux_outline(
        &self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(handle) = self.aux_outline_focus.get(index) else {
            return false;
        };
        window.focus(handle, cx);
        true
    }

    pub(crate) fn preferences_probe(&self) -> PreferencesProbe {
        let data = &self.data.workbench;
        PreferencesProbe {
            layout: data.settings.clone(),
            pointer: data.pointer.clone(),
            timer: data.timer.clone(),
            warning: data.warning,
            clock: data.clock.is_some(),
            debug: data.debug.is_some(),
        }
    }
}

#[cfg(test)]
mod bottom_bar_budget_tests {
    use super::Presenter;

    #[test]
    fn label_width_estimator_weights_cjk_above_ascii() {
        let ascii = Presenter::estimate_label_px("Return", 14.0);
        let cjk = Presenter::estimate_label_px("返回第页工具", 14.0);
        assert!(
            cjk > ascii * 1.5,
            "6 CJK chars ({cjk}) must weigh much more than 6 ASCII chars ({ascii})"
        );
    }
}
