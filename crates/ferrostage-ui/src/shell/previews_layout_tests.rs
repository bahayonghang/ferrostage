use super::*;

struct PreviewsRasterBackend {
    metadata: DocumentMetadata,
}

impl ferrostage_pdf::raster::RasterBackend for PreviewsRasterBackend {
    fn probe(
        &mut self,
        _: Vec<u8>,
    ) -> Result<ferrostage_pdf::DocumentMetadata, ferrostage_pdf::PdfError> {
        Ok(self.metadata.clone())
    }
    fn load(
        &mut self,
        _: ferrostage_core::DocumentGeneration,
        bytes: Vec<u8>,
    ) -> Result<ferrostage_pdf::DocumentMetadata, ferrostage_pdf::PdfError> {
        self.probe(bytes)
    }
    fn render(
        &mut self,
        _: ferrostage_core::DocumentGeneration,
        page: PhysicalPage,
        _: ferrostage_core::NormalizedRect,
        size: ferrostage_pdf::PixelSize,
    ) -> Result<ferrostage_core::BgraFrame, ferrostage_pdf::PdfError> {
        let tag = (page.0 as u8).saturating_add(10);
        ferrostage_core::BgraFrame::new(
            size.width,
            size.height,
            size.width as usize * 4,
            vec![tag; size.width as usize * size.height as usize * 4],
        )
        .map_err(|_| ferrostage_pdf::PdfError::InvalidBitmap)
    }
    fn remove(&mut self, _: ferrostage_core::DocumentGeneration) {}
}

fn notes_free_session(
    page_count: usize,
    width: f32,
    height: f32,
    outline: ferrostage_pdf::PdfOutline,
) -> crate::workbench::DocumentSession {
    let metadata = DocumentMetadata {
        pages: (0..page_count)
            .map(|index| ferrostage_pdf::PageMetadata {
                page: PhysicalPage(index),
                width_points: width,
                height_points: height,
                rotation_degrees: 0,
                label: None,
            })
            .collect(),
    };
    let structure = ferrostage_pdf::DocumentStructure {
        outline,
        pages: metadata
            .pages
            .iter()
            .map(|page| ferrostage_pdf::structure::PageStructure {
                presentation: Default::default(),
                page: page.page,
                geometry: ferrostage_pdf::structure::PageGeometry {
                    bounds: [0., 0., width, height],
                    rotation_degrees: 0,
                },
                media: vec![],
            })
            .collect(),
        diagnostics: vec![],
    };
    crate::workbench::DocumentSession::build(metadata, structure).unwrap()
}

fn previews_outline_fixture(page_count: usize) -> ferrostage_pdf::PdfOutline {
    ferrostage_pdf::PdfOutline {
        entries: vec![
            ferrostage_pdf::PdfOutlineEntry {
                id: 0,
                parent: None,
                depth: 1,
                title: Some("导言".into()),
                page: Some(PhysicalPage(0)),
                issue: None,
            },
            ferrostage_pdf::PdfOutlineEntry {
                id: 1,
                parent: Some(0),
                depth: 2,
                title: Some("1.1 背景与目标".into()),
                page: Some(PhysicalPage(1.min(page_count - 1))),
                issue: None,
            },
            ferrostage_pdf::PdfOutlineEntry {
                id: 2,
                parent: None,
                depth: 1,
                title: Some("核心方案".into()),
                page: Some(PhysicalPage(3.min(page_count - 1))),
                issue: None,
            },
            ferrostage_pdf::PdfOutlineEntry {
                id: 3,
                parent: None,
                depth: 1,
                title: Some("外部链接".into()),
                page: None,
                issue: Some(ferrostage_pdf::PdfOutlineIssue::External),
            },
            ferrostage_pdf::PdfOutlineEntry {
                id: 4,
                parent: None,
                depth: 1,
                title: None,
                page: None,
                issue: Some(ferrostage_pdf::PdfOutlineIssue::Unavailable),
            },
        ],
        partial: false,
    }
}

fn load_notes_free(
    shell: &Entity<Shell>,
    handle: AnyWindowHandle,
    page_count: usize,
    page_size: (f32, f32),
    outline: ferrostage_pdf::PdfOutline,
    with_worker: bool,
    cx: &mut TestAppContext,
) {
    let session = notes_free_session(page_count, page_size.0, page_size.1, outline);
    let metadata = session.metadata.clone();
    shell.update(cx, |s, cx| {
        if with_worker {
            let worker = ferrostage_render::RenderHandle::with_backend(
                move || {
                    Box::new(PreviewsRasterBackend {
                        metadata: metadata.clone(),
                    })
                },
                ferrostage_render::CacheBudgets::default(),
            )
            .unwrap();
            worker
                .load_active(ferrostage_core::DocumentGeneration(5), vec![1])
                .unwrap()
                .recv()
                .unwrap()
                .unwrap();
            s.renderer = Ok(worker);
        }
        s.finish_import(
            PathBuf::from("notes-free-deck.pdf"),
            ferrostage_core::DocumentGeneration(5),
            session,
            cx,
        );
    });
    redraw(handle, cx);
}

fn settle_shell_render(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut TestAppContext) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        shell.update(cx, |s, cx| {
            s.update_render();
            cx.notify();
        });
        redraw(handle, cx);
        let done = shell.read_with(cx, |s, _| {
            s.workbench
                .requested_surfaces()
                .iter()
                .filter(|surface| {
                    matches!(
                        surface,
                        crate::workbench::Surface::Current
                            | crate::workbench::Surface::Next
                            | crate::workbench::Surface::Lookahead
                    )
                })
                .all(|surface| s.workbench.frame(*surface).is_some())
        });
        if done {
            break;
        }
        assert!(Instant::now() < deadline, "shell render did not settle");
        std::thread::sleep(Duration::from_millis(2));
    }
    redraw(handle, cx);
}

fn presenter_has_texture(
    handle: AnyWindowHandle,
    surface: crate::workbench::Surface,
    cx: &mut TestAppContext,
) -> bool {
    handle
        .downcast::<Presenter>()
        .unwrap()
        .update(cx, |view, _, _| view.has_texture(surface))
        .unwrap()
}

#[gpui::test]
fn full_stage_edges_align_with_top_and_bottom_bars_in_ready_and_presenting(
    cx: &mut TestAppContext,
) {
    use crate::workbench::WorkbenchLayout;
    let fixture = SaveFixture::new();
    fixture.unblock();
    let (shell, handle) = workbench_fixture(cx);
    shell.update(cx, |s, _| {
        s.store = fixture.store();
        s.topology_valid = true;
        s.warnings.clear();
        s.shortcut_warnings.clear();
        s.error = None;
        s.monitor_error = None;
        s.settings.dirty = false;
    });
    cx.test_window(handle)
        .simulate_resize(size(px(1440.), px(900.)));

    // Check Standard and NotesFirst (notes document) AND Previews (notes-free document)
    // in both Ready and Presenting stages.
    for (notes_free, mode, expected_layout) in [
        (
            false,
            ferrostage_settings::StartMode::Dual,
            WorkbenchLayout::Standard,
        ),
        (
            false,
            ferrostage_settings::StartMode::DualNotes,
            WorkbenchLayout::NotesFirst,
        ),
        (
            true,
            ferrostage_settings::StartMode::Dual,
            WorkbenchLayout::Previews,
        ),
    ] {
        if notes_free {
            shell.update(cx, |s, cx| {
                if s.state.stage() == SessionStage::Presenting {
                    s.apply(Command::StopPresentation, cx);
                }
            });
            load_notes_free(
                &shell,
                handle,
                4,
                (640., 360.),
                previews_outline_fixture(4),
                false,
                cx,
            );
        }
        shell.update(cx, |s, cx| {
            s.settings.settings.display.start_mode = mode;
            cx.notify();
        });
        for presenting in [false, true] {
            shell.update(cx, |s, cx| {
                if presenting && s.state.stage() != SessionStage::Presenting {
                    s.apply(
                        Command::StartPresentation {
                            audience_available: true,
                        },
                        cx,
                    );
                } else if !presenting && s.state.stage() == SessionStage::Presenting {
                    s.apply(Command::StopPresentation, cx);
                }
                assert_eq!(s.workbench_layout(), expected_layout);
                cx.notify();
            });
            redraw(handle, cx);
            let mut visual = gpui::VisualTestContext::from_window(handle, cx);
            let top_bar = visual.debug_bounds("presenter-top-bar").unwrap();
            let bottom_bar = visual.debug_bounds("presenter-bottom-bar").unwrap();
            let content = visual.debug_bounds("presenter-content").unwrap();
            let splits = visual.debug_bounds("workbench-splits").unwrap();
            let (left_pane, right_pane) = if expected_layout == WorkbenchLayout::NotesFirst {
                (
                    visual.debug_bounds("notes-panel").unwrap(),
                    visual.debug_bounds("previews-column").unwrap(),
                )
            } else {
                (
                    visual.debug_bounds("current-pane").unwrap(),
                    visual.debug_bounds("next-notes-pane").unwrap(),
                )
            };
            assert!(
                f32::from(left_pane.left() - top_bar.left()).abs() <= 1.,
                "{expected_layout:?} presenting={presenting}: left edge mismatch {left_pane:?} vs {top_bar:?}"
            );
            assert!(
                f32::from(left_pane.left() - bottom_bar.left()).abs() <= 1.,
                "{expected_layout:?} presenting={presenting}: left edge vs bottom bar {left_pane:?} vs {bottom_bar:?}"
            );
            assert!(
                f32::from(right_pane.right() - top_bar.right()).abs() <= 1.,
                "{expected_layout:?} presenting={presenting}: right edge mismatch {right_pane:?} vs {top_bar:?}"
            );
            assert!(
                f32::from(right_pane.right() - bottom_bar.right()).abs() <= 1.,
                "{expected_layout:?} presenting={presenting}: right edge vs bottom bar {right_pane:?} vs {bottom_bar:?}"
            );
            // Vertical padding stays on the 4px spacing scale: 12px Ready / 8px Presenting.
            let expected_pad = if presenting { 8. } else { 12. };
            assert!(
                f32::from(content.top() - top_bar.bottom()).abs() <= 1.,
                "{expected_layout:?} presenting={presenting}: content top mismatch"
            );
            assert!(
                f32::from(bottom_bar.top() - content.bottom()).abs() <= 1.,
                "{expected_layout:?} presenting={presenting}: content bottom mismatch"
            );
            assert!(
                (f32::from(splits.top() - content.top()) - expected_pad).abs() <= 1.,
                "{expected_layout:?} presenting={presenting}: top gap {:?}",
                splits.top() - content.top()
            );
            let lowest = visual
                .debug_bounds("presenter-error")
                .map_or(splits.bottom(), |banner| banner.bottom());
            assert!(
                (f32::from(content.bottom() - lowest) - expected_pad).abs() <= 1.,
                "{expected_layout:?} presenting={presenting}: bottom gap {:?}",
                content.bottom() - lowest
            );
            if expected_layout == WorkbenchLayout::Previews {
                let divider = visual.debug_bounds("horizontal-split").unwrap();
                assert!(
                    (f32::from(right_pane.left() - left_pane.right()) - 8.).abs() <= 1.,
                    "Previews gutter must be an exact 8px splitter without extra gap"
                );
                assert!(
                    visual.debug_bounds("horizontal-split-active").is_none(),
                    "splitter stays clear at rest without triple vertical lines: {divider:?}"
                );
                // Active drag highlights the splitter guide; releasing restores clean rest state.
                visual.simulate_mouse_down(
                    divider.center(),
                    gpui::MouseButton::Left,
                    gpui::Modifiers::default(),
                );
                drop(visual);
                redraw(handle, cx);
                let mut visual = gpui::VisualTestContext::from_window(handle, cx);
                assert!(visual.debug_bounds("horizontal-split-active").is_some());
                visual.simulate_mouse_up(
                    divider.center(),
                    gpui::MouseButton::Left,
                    gpui::Modifiers::default(),
                );
                drop(visual);
                redraw(handle, cx);
                let mut visual = gpui::VisualTestContext::from_window(handle, cx);
                assert!(visual.debug_bounds("horizontal-split-active").is_none());
            }
        }
    }
}

#[gpui::test]
fn previews_next_card_fits_aspect_ratio_tightly_and_end_slide_stays_restrained(
    cx: &mut TestAppContext,
) {
    let (shell, handle) = workbench_fixture(cx);
    cx.test_window(handle)
        .simulate_resize(size(px(1700.), px(1000.)));

    // 16:9 notes-free deck with 4 slides (Lookahead active below Next).
    load_notes_free(
        &shell,
        handle,
        4,
        (640., 360.),
        Default::default(),
        false,
        cx,
    );
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let right_col = visual.debug_bounds("next-notes-pane").unwrap();
        let next_pane = visual.debug_bounds("next-pane").unwrap();
        let next_caption = visual.debug_bounds("next-caption").unwrap();
        let next_frame = visual.debug_bounds("next-frame").unwrap();
        let aux_pane = visual.debug_bounds("aux-pane").unwrap();

        // Next card is compact and never stretches to fill the full column height.
        assert!(
            next_pane.size.height < right_col.size.height * 0.50,
            "Next card must not stretch dead vertical void: {next_pane:?} in {right_col:?}"
        );
        // Frame adheres closely to natural 16:9 aspect ratio.
        let ratio = f32::from(next_frame.size.width) / f32::from(next_frame.size.height);
        assert!(
            (ratio - 16. / 9.).abs() < 0.05,
            "Next frame aspect ratio {ratio} must match 16:9 ({next_frame:?})"
        );
        // Caption sits flush 4px directly above the thumbnail frame.
        let caption_gap = f32::from(next_frame.top() - next_caption.bottom());
        assert!(
            (caption_gap - 4.).abs() <= 1.5,
            "Caption must sit on 4px rhythm above thumbnail, got {caption_gap}px"
        );
        assert!(next_pane.bottom() <= aux_pane.top());
        assert!(aux_pane.bottom() <= right_col.bottom() + px(1.));
    }

    // 4:3 notes-free deck adapts frame geometry to 4:3 automatically (wider/taller than 16:9,
    // fitting exact 4:3 when within the vertical cap and clamping cleanly when Lookahead shares space).
    load_notes_free(
        &shell,
        handle,
        2,
        (640., 480.),
        Default::default(),
        false,
        cx,
    );
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let next_frame = visual.debug_bounds("next-frame").unwrap();
        let ratio = f32::from(next_frame.size.width) / f32::from(next_frame.size.height);
        assert!(
            (ratio - 4. / 3.).abs() < 0.05,
            "Next frame aspect ratio {ratio} must match 4:3 ({next_frame:?})"
        );
    }

    // Portrait 3:4 deck + wide dragged right column must clamp Next so Auxiliary Pane keeps space.
    load_notes_free(
        &shell,
        handle,
        4,
        (360., 480.),
        previews_outline_fixture(4),
        false,
        cx,
    );
    shell.update(cx, |s, cx| {
        s.workbench.previews_ratio = Some(0.60);
        cx.notify();
    });
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let right_col = visual.debug_bounds("next-notes-pane").unwrap();
        let next_pane = visual.debug_bounds("next-pane").unwrap();
        let aux_pane = visual.debug_bounds("aux-pane").unwrap();
        assert!(
            next_pane.size.height <= right_col.size.height * 0.50,
            "Portrait/wide Next card must stay capped: {next_pane:?} vs {right_col:?}"
        );
        assert!(
            aux_pane.size.height >= right_col.size.height * 0.45,
            "Auxiliary Pane must retain generous space below capped Next card: {aux_pane:?}"
        );
        assert!(next_pane.bottom() <= aux_pane.top());
        assert!(aux_pane.bottom() <= right_col.bottom() + px(1.));
    }

    // Final slide: restrained end-of-document placeholder without stretched empty void.
    shell.update(cx, |s, cx| {
        s.apply(Command::JumpTo(PhysicalPage(3)), cx);
    });
    redraw(handle, cx);
    let mut visual = gpui::VisualTestContext::from_window(handle, cx);
    let next_pane = visual.debug_bounds("next-pane").unwrap();
    let end = visual.debug_bounds("next-end").unwrap();
    let aux_pane = visual.debug_bounds("aux-pane").unwrap();
    assert!(visual.debug_bounds("next-frame").is_none());
    assert!(
        next_pane.size.height < px(140.),
        "Final-slide Next card must stay compact: {next_pane:?}"
    );
    assert!(end.bottom() <= next_pane.bottom());
    assert!(next_pane.bottom() <= aux_pane.top());
}

#[gpui::test]
fn previews_chapter_directory_jumps_by_click_and_keyboard_without_extra_advance(
    cx: &mut TestAppContext,
) {
    use crate::workbench::Surface;
    let (shell, handle) = workbench_fixture(cx);
    cx.test_window(handle)
        .simulate_resize(size(px(1440.), px(900.)));
    load_notes_free(
        &shell,
        handle,
        5,
        (640., 360.),
        previews_outline_fixture(5),
        true,
        cx,
    );
    settle_shell_render(&shell, handle, cx);

    // Default Auxiliary Pane shows Chapter Directory and does NOT schedule Lookahead.
    shell.read_with(cx, |s, _| {
        assert!(
            !s.workbench
                .requested_surfaces()
                .contains(&Surface::Lookahead)
        );
        assert!(s.workbench.frame(Surface::Lookahead).is_none());
    });
    assert!(!presenter_has_texture(handle, Surface::Lookahead, cx));
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("aux-outline-list").is_some());
        assert!(visual.debug_bounds("aux-lookahead-frame").is_none());
        assert!(visual.debug_bounds("aux-outline-active-0").is_some());
        assert!(visual.debug_bounds("aux-outline-reason-3").is_some());
        assert!(visual.debug_bounds("aux-outline-reason-4").is_some());
    }

    // Real mouse click on depth-1 chapter targeting page 3 jumps ONLY to page 3 (no extra advance).
    click_control(handle, "aux-outline-2", cx);
    redraw(handle, cx);
    shell.read_with(cx, |s, _| {
        assert_eq!(s.state.current_page(), PhysicalPage(3));
        assert_eq!(s.state.audience_snapshot().current_page, PhysicalPage(3));
    });
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("aux-outline-active-2").is_some());
        assert!(visual.debug_bounds("aux-outline-active-0").is_none());
    }

    // Clicking disabled External (3) and Unavailable (4) rows is completely inert.
    let before = shell.read_with(cx, |s, _| (s.state.clone(), s.state.audience_snapshot()));
    for id in ["aux-outline-3", "aux-outline-4"] {
        click_control(handle, id, cx);
        redraw(handle, cx);
        shell.read_with(cx, |s, _| {
            assert_eq!(s.state, before.0);
            assert_eq!(s.state.audience_snapshot(), before.1);
        });
    }

    // Keyboard activation (Enter and Space) on a focused chapter row in Ready & Presenting
    // jumps directly without triggering global Space -> Next extra advance.
    for (presenting, key, index, expected_page) in [
        (false, "enter", 0, PhysicalPage(0)),
        (false, "space", 1, PhysicalPage(1)),
        (true, "enter", 2, PhysicalPage(3)),
        (true, "space", 0, PhysicalPage(0)),
    ] {
        shell.update(cx, |s, cx| {
            if presenting && s.state.stage() != SessionStage::Presenting {
                s.apply(
                    Command::StartPresentation {
                        audience_available: true,
                    },
                    cx,
                );
            } else if !presenting && s.state.stage() == SessionStage::Presenting {
                s.apply(Command::StopPresentation, cx);
            }
            cx.notify();
        });
        redraw(handle, cx);
        let focused = handle
            .downcast::<Presenter>()
            .unwrap()
            .update(cx, |view, window, cx| {
                view.focus_aux_outline(index, window, cx)
            })
            .unwrap();
        assert!(focused);
        cx.simulate_keystrokes(handle, key);
        redraw(handle, cx);
        shell.read_with(cx, |s, _| {
            assert_eq!(
                s.state.current_page(),
                expected_page,
                "presenting={presenting} key={key} must jump without extra advance"
            );
        });
    }

    // Left-click on Current and Next still advances by exactly one step.
    click_control(handle, "current-pane", cx);
    redraw(handle, cx);
    shell.read_with(cx, |s, _| {
        assert_eq!(s.state.current_page(), PhysicalPage(1))
    });
    click_control(handle, "next-pane", cx);
    redraw(handle, cx);
    shell.read_with(cx, |s, _| {
        assert_eq!(s.state.current_page(), PhysicalPage(2))
    });

    // Long Chapter Directory scrolls cleanly and highlights the deep active chapter.
    shell.update(cx, |s, cx| {
        s.apply(Command::StopPresentation, cx);
    });
    let long_outline = ferrostage_pdf::PdfOutline {
        entries: (0..25)
            .map(|id| ferrostage_pdf::PdfOutlineEntry {
                id,
                parent: (id % 2 == 1).then(|| id - 1),
                depth: if id % 2 == 0 { 1 } else { 2 },
                title: Some(format!("Section {id}")),
                page: Some(PhysicalPage(id % 5)),
                issue: None,
            })
            .collect(),
        partial: true,
    };
    load_notes_free(&shell, handle, 5, (640., 360.), long_outline, false, cx);
    shell.update(cx, |s, cx| {
        s.apply(Command::JumpTo(PhysicalPage(4)), cx);
    });
    redraw(handle, cx);
    cx.run_until_parked();
    cx.test_window(handle).simulate_scheduled_frame();
    redraw(handle, cx);
    let mut visual = gpui::VisualTestContext::from_window(handle, cx);
    assert!(visual.debug_bounds("aux-outline-partial").is_some());
    assert!(visual.debug_bounds("aux-outline-list").is_some());
}

#[gpui::test]
fn previews_lookahead_renders_switches_retires_and_keeps_audience_isolated(
    cx: &mut TestAppContext,
) {
    use crate::workbench::Surface;
    let (shell, handle) = workbench_fixture(cx);
    cx.test_window(handle)
        .simulate_resize(size(px(1440.), px(900.)));

    // Case A: NO Chapter Directory + 4 pages -> Lookahead auto-activates on page 0 (+2 = page 2).
    load_notes_free(
        &shell,
        handle,
        4,
        (640., 360.),
        Default::default(),
        true,
        cx,
    );
    settle_shell_render(&shell, handle, cx);
    shell.read_with(cx, |s, _| {
        let lookahead = s
            .workbench
            .frame(Surface::Lookahead)
            .expect("lookahead frame");
        assert_eq!(lookahead.request.page, PhysicalPage(2));
        assert_eq!(
            lookahead.request.priority,
            ferrostage_render::RenderPriority::Presenter
        );
        assert!(
            s.workbench
                .surface_targets
                .contains_key(&Surface::Lookahead)
        );
    });
    assert!(presenter_has_texture(handle, Surface::Lookahead, cx));
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("aux-mode-switch").is_none());
        let frame = visual.debug_bounds("aux-lookahead-frame").unwrap();
        let ratio = f32::from(frame.size.width) / f32::from(frame.size.height);
        assert!((ratio - 16. / 9.).abs() < 0.05, "Lookahead aspect {ratio}");
        assert!(visual.debug_bounds("surface-Lookahead").is_some());
    }
    // Clicking Lookahead preview is strictly read-only (no slide advance).
    click_control(handle, "aux-lookahead-frame", cx);
    redraw(handle, cx);
    shell.read_with(cx, |s, _| {
        assert_eq!(s.state.current_page(), PhysicalPage(0))
    });

    // Advance to page 2 (penultimate, no +2): Lookahead strictly retires and NO placeholder shows.
    shell.update(cx, |s, cx| {
        s.apply(Command::JumpTo(PhysicalPage(2)), cx);
    });
    settle_shell_render(&shell, handle, cx);
    shell.read_with(cx, |s, _| {
        assert!(
            !s.workbench
                .requested_surfaces()
                .contains(&Surface::Lookahead)
        );
        assert!(s.workbench.frame(Surface::Lookahead).is_none());
        assert!(
            !s.workbench
                .surface_targets
                .contains_key(&Surface::Lookahead)
        );
        assert!(s.workbench.frame(Surface::Prefetch(2)).is_some());
        assert!(s.workbench.frame(Surface::Prefetch(3)).is_some());
    });
    assert!(!presenter_has_texture(handle, Surface::Lookahead, cx));
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(
            visual.debug_bounds("aux-pane").is_none(),
            "no fabricated placeholder when neither outline nor +2 exists"
        );
        assert!(visual.debug_bounds("next-pane").is_some());
    }

    // Case B: BOTH Chapter Directory AND +2 exist (5 pages) -> switcher defaults to Directory.
    load_notes_free(
        &shell,
        handle,
        5,
        (640., 360.),
        previews_outline_fixture(5),
        true,
        cx,
    );
    settle_shell_render(&shell, handle, cx);
    let audience_before = shell.read_with(cx, |s, cx| {
        (s.state.audience_snapshot(), s.snapshot.read(cx).clone())
    });
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("aux-mode-switch").is_some());
        assert!(visual.debug_bounds("aux-outline-list").is_some());
        assert!(visual.debug_bounds("aux-lookahead-frame").is_none());
    }
    assert!(!presenter_has_texture(handle, Surface::Lookahead, cx));

    // Switch to +2 Lookahead: schedules Surface::Lookahead without touching AudienceProjectionSnapshot.
    click_control(handle, "aux-mode-lookahead", cx);
    settle_shell_render(&shell, handle, cx);
    shell.read_with(cx, |s, cx| {
        assert_eq!(
            s.workbench.frame(Surface::Lookahead).unwrap().request.page,
            PhysicalPage(2)
        );
        assert_eq!(s.state.audience_snapshot(), audience_before.0);
        assert_eq!(*s.snapshot.read(cx), audience_before.1);
    });
    assert!(presenter_has_texture(handle, Surface::Lookahead, cx));

    // Switch back to Directory: strictly retires Lookahead frames, requests, targets, and GPU texture.
    click_control(handle, "aux-mode-directory", cx);
    settle_shell_render(&shell, handle, cx);
    shell.read_with(cx, |s, cx| {
        assert!(
            !s.workbench
                .requested_surfaces()
                .contains(&Surface::Lookahead)
        );
        assert!(s.workbench.frame(Surface::Lookahead).is_none());
        assert!(
            !s.workbench
                .surface_targets
                .contains_key(&Surface::Lookahead)
        );
        assert!(s.workbench.frame(Surface::Prefetch(0)).is_some());
        assert!(s.workbench.frame(Surface::Prefetch(1)).is_some());
        assert_eq!(s.state.audience_snapshot(), audience_before.0);
        assert_eq!(*s.snapshot.read(cx), audience_before.1);
    });
    assert!(!presenter_has_texture(handle, Surface::Lookahead, cx));

    // Switch to Lookahead again, then advance to penultimate page (3): Lookahead retires,
    // Directory stays visible, and switcher hides because +2 no longer exists.
    click_control(handle, "aux-mode-lookahead", cx);
    settle_shell_render(&shell, handle, cx);
    assert!(presenter_has_texture(handle, Surface::Lookahead, cx));
    shell.update(cx, |s, cx| {
        s.apply(Command::JumpTo(PhysicalPage(3)), cx);
    });
    settle_shell_render(&shell, handle, cx);
    assert!(!presenter_has_texture(handle, Surface::Lookahead, cx));
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("aux-outline-list").is_some());
        assert!(visual.debug_bounds("aux-mode-switch").is_none());
    }

    // Case C: 2-page notes-free deck without outline -> no Auxiliary Pane at all.
    load_notes_free(
        &shell,
        handle,
        2,
        (640., 360.),
        Default::default(),
        true,
        cx,
    );
    settle_shell_render(&shell, handle, cx);
    assert!(!presenter_has_texture(handle, Surface::Lookahead, cx));
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("aux-pane").is_none());
        assert!(visual.debug_bounds("next-pane").is_some());
    }

    // Case D: Closing document (return_home) strictly retires active Lookahead surface & texture.
    load_notes_free(
        &shell,
        handle,
        4,
        (640., 360.),
        Default::default(),
        true,
        cx,
    );
    settle_shell_render(&shell, handle, cx);
    assert!(presenter_has_texture(handle, Surface::Lookahead, cx));
    shell.update(cx, |s, cx| s.return_home(cx));
    redraw(handle, cx);
    shell.read_with(cx, |s, _| {
        assert!(s.workbench.frame(Surface::Lookahead).is_none());
        assert!(
            !s.workbench
                .requested_surfaces()
                .contains(&Surface::Lookahead)
        );
        assert!(
            !s.workbench
                .surface_targets
                .contains_key(&Surface::Lookahead)
        );
    });
    assert!(!presenter_has_texture(handle, Surface::Lookahead, cx));
}

#[gpui::test]
fn previews_narrow_viewport_stacks_cleanly_without_overflow_and_keeps_session_split(
    cx: &mut TestAppContext,
) {
    let fixture = SaveFixture::new();
    fixture.unblock();
    let (shell, handle) = workbench_fixture(cx);
    let saved_presenter = shell.update(cx, |s, _| {
        s.store = fixture.store();
        s.settings.settings.presenter.clone()
    });

    for (with_outline, width, height) in [
        (true, 799., 960.),
        (false, 799., 960.),
        (true, 680., 760.),
        (false, 680., 760.),
    ] {
        load_notes_free(
            &shell,
            handle,
            5,
            (640., 360.),
            if with_outline {
                previews_outline_fixture(5)
            } else {
                Default::default()
            },
            false,
            cx,
        );
        cx.test_window(handle)
            .simulate_resize(size(px(width), px(height)));
        redraw(handle, cx);
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let splits = visual.debug_bounds("workbench-splits").unwrap();
        let current = visual.debug_bounds("current-pane").unwrap();
        let right_col = visual.debug_bounds("next-notes-pane").unwrap();
        let next = visual.debug_bounds("next-pane").unwrap();
        let aux = visual.debug_bounds("aux-pane").unwrap();
        assert!(
            current.bottom() <= right_col.top(),
            "{width}x{height} outline={with_outline}: current overlaps right_col"
        );
        assert!(
            next.bottom() <= aux.top(),
            "{width}x{height} outline={with_outline}: next overlaps aux"
        );
        assert!(
            aux.bottom() <= right_col.bottom() + px(1.),
            "{width}x{height} outline={with_outline}: aux overflows vertically ({aux:?} vs {right_col:?})"
        );
        assert!(
            next.right() <= splits.right() + px(1.) && aux.right() <= splits.right() + px(1.),
            "{width}x{height} outline={with_outline}: horizontal overflow"
        );
    }

    // Back to wide viewport: dragging horizontal-split only updates session previews_ratio
    // and never mutates persisted next_slide_ratio / notes_ratio.
    cx.test_window(handle)
        .simulate_resize(size(px(1600.), px(900.)));
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let divider = visual.debug_bounds("horizontal-split").unwrap();
        let splits = visual.debug_bounds("workbench-splits").unwrap();
        let target = gpui::point(splits.left() + splits.size.width * 0.60, divider.center().y);
        visual.simulate_mouse_down(
            divider.center(),
            gpui::MouseButton::Left,
            gpui::Modifiers::default(),
        );
        visual.simulate_mouse_move(
            target,
            Some(gpui::MouseButton::Left),
            gpui::Modifiers::default(),
        );
        visual.simulate_mouse_up(target, gpui::MouseButton::Left, gpui::Modifiers::default());
    }
    redraw(handle, cx);
    shell.read_with(cx, |s, _| {
        assert!((s.workbench.previews_ratio.unwrap() - 0.40).abs() < 0.01);
        assert_eq!(s.settings.settings.presenter, saved_presenter);
        assert!(!s.settings.dirty);
    });
}

#[gpui::test]
fn previews_auxiliary_outline_focus_scrolls_offscreen_row_into_view(cx: &mut TestAppContext) {
    let (shell, handle) = workbench_fixture(cx);
    let outline = ferrostage_pdf::PdfOutline {
        entries: (0..18)
            .map(|i| ferrostage_pdf::PdfOutlineEntry {
                id: i,
                parent: None,
                depth: 1,
                title: Some(format!("Section {}", i + 1)),
                page: Some(PhysicalPage(i)),
                issue: None,
            })
            .collect(),
        partial: false,
    };
    load_notes_free(&shell, handle, 18, (640., 360.), outline, false, cx);
    cx.test_window(handle)
        .simulate_resize(size(px(1200.), px(720.)));
    redraw(handle, cx);

    let (list_before, last_before) = {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        (
            visual.debug_bounds("aux-outline-list").unwrap(),
            visual.debug_bounds("aux-outline-17").unwrap(),
        )
    };
    assert!(
        last_before.bottom() > list_before.bottom(),
        "precondition: final outline row must begin below the scroll viewport ({last_before:?} vs {list_before:?})"
    );

    handle
        .downcast::<Presenter>()
        .unwrap()
        .update(cx, |presenter, window, cx| {
            presenter.focus_aux_outline_row(17, window, cx);
        })
        .unwrap();
    redraw(handle, cx);
    cx.test_window(handle).simulate_scheduled_frame();
    redraw(handle, cx);

    let mut visual = gpui::VisualTestContext::from_window(handle, cx);
    let list_after = visual.debug_bounds("aux-outline-list").unwrap();
    let last_after = visual.debug_bounds("aux-outline-17").unwrap();
    assert!(
        last_after.top() >= list_after.top() - px(1.)
            && last_after.bottom() <= list_after.bottom() + px(1.),
        "focusing an off-screen auxiliary outline row must scroll it into view ({last_after:?} vs {list_after:?})"
    );
}

#[gpui::test]
fn previews_auxiliary_outline_click_across_frames_jumps_without_scrolling_away(
    cx: &mut TestAppContext,
) {
    const ROW_IDS: [&str; 18] = [
        "aux-outline-0",
        "aux-outline-1",
        "aux-outline-2",
        "aux-outline-3",
        "aux-outline-4",
        "aux-outline-5",
        "aux-outline-6",
        "aux-outline-7",
        "aux-outline-8",
        "aux-outline-9",
        "aux-outline-10",
        "aux-outline-11",
        "aux-outline-12",
        "aux-outline-13",
        "aux-outline-14",
        "aux-outline-15",
        "aux-outline-16",
        "aux-outline-17",
    ];
    const ACTIVE_IDS: [&str; 18] = [
        "aux-outline-active-0",
        "aux-outline-active-1",
        "aux-outline-active-2",
        "aux-outline-active-3",
        "aux-outline-active-4",
        "aux-outline-active-5",
        "aux-outline-active-6",
        "aux-outline-active-7",
        "aux-outline-active-8",
        "aux-outline-active-9",
        "aux-outline-active-10",
        "aux-outline-active-11",
        "aux-outline-active-12",
        "aux-outline-active-13",
        "aux-outline-active-14",
        "aux-outline-active-15",
        "aux-outline-active-16",
        "aux-outline-active-17",
    ];
    let (shell, handle) = workbench_fixture(cx);
    let outline = ferrostage_pdf::PdfOutline {
        entries: (0..18)
            .map(|i| ferrostage_pdf::PdfOutlineEntry {
                id: i,
                parent: None,
                depth: if i % 4 == 0 { 1 } else { 2 },
                title: Some(format!("Section {}", i + 1)),
                page: Some(PhysicalPage(i)),
                issue: None,
            })
            .collect(),
        partial: false,
    };
    load_notes_free(&shell, handle, 18, (640., 360.), outline, false, cx);
    cx.test_window(handle)
        .simulate_resize(size(px(1200.), px(720.)));
    redraw(handle, cx);

    // 1. Clicking a middle fully-visible row across real render frames must jump on the
    //    first click and must not yank the row to the top of the list.
    let (mid_index, list_before, mid_before) = {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let list = visual.debug_bounds("aux-outline-list").unwrap();
        (2..18)
            .find_map(|i| {
                let b = visual.debug_bounds(ROW_IDS[i])?;
                (b.top() >= list.top() + px(8.) && b.bottom() <= list.bottom() - px(8.))
                    .then_some((i, list, b))
            })
            .expect("precondition: must have a fully visible middle outline row")
    };
    let mid_rel_before = mid_before.top() - list_before.top();
    let mid_id = ROW_IDS[mid_index];
    click_control_across_frames(handle, mid_id, cx);
    cx.test_window(handle).simulate_scheduled_frame();
    redraw(handle, cx);
    shell.read_with(cx, |s, _| {
        assert_eq!(
            s.state.current_page(),
            PhysicalPage(mid_index),
            "across-frame click on visible auxiliary outline row must jump immediately"
        );
    });
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let list_after = visual.debug_bounds("aux-outline-list").unwrap();
        let mid_after = visual.debug_bounds(mid_id).unwrap();
        let mid_rel_after = mid_after.top() - list_after.top();
        assert!(
            f32::from(mid_rel_after - mid_rel_before).abs() <= 1.,
            "clicking an already-visible outline row must not snap it to the top (rel {mid_rel_before:?} vs {mid_rel_after:?}, list {list_before:?} -> {list_after:?}, row {mid_before:?} -> {mid_after:?})"
        );
        assert!(visual.debug_bounds(ACTIVE_IDS[mid_index]).is_some());
    }

    // 2. Keyboard/programmatic focus on an already-visible row must also keep scroll stationary.
    let visible_index = if mid_index > 1 { mid_index - 1 } else { 1 };
    let visible_id = ROW_IDS[visible_index];
    let visible_before = {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        visual.debug_bounds(visible_id).unwrap()
    };
    handle
        .downcast::<Presenter>()
        .unwrap()
        .update(cx, |presenter, window, cx| {
            presenter.focus_aux_outline_row(visible_index, window, cx);
        })
        .unwrap();
    redraw(handle, cx);
    cx.test_window(handle).simulate_scheduled_frame();
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let visible_after = visual.debug_bounds(visible_id).unwrap();
        assert!(
            f32::from(visible_after.top() - visible_before.top()).abs() <= 1.,
            "focusing an already-visible outline row must not shift the list ({visible_before:?} vs {visible_after:?})"
        );
    }

    // 3. Clicking a partially clipped row at the bottom viewport edge across frames must not
    //    scroll away while pressed, must jump on release, and then reveal the full active row.
    shell.update(cx, |s, cx| {
        s.apply(Command::JumpTo(PhysicalPage(0)), cx);
        cx.notify();
    });
    redraw(handle, cx);
    cx.test_window(handle).simulate_scheduled_frame();
    redraw(handle, cx);
    let mut partial_target = None;
    for height in [720., 708., 696., 684., 672., 660.] {
        cx.test_window(handle)
            .simulate_resize(size(px(1200.), px(height)));
        redraw(handle, cx);
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let list = visual.debug_bounds("aux-outline-list").unwrap();
        if let Some((idx, bounds)) = (1..18).find_map(|i| {
            let b = visual.debug_bounds(ROW_IDS[i])?;
            (b.top() < list.bottom() - px(4.) && b.bottom() > list.bottom() + px(4.))
                .then_some((i, b))
        }) {
            partial_target = Some((idx, bounds, list));
            break;
        }
    }
    let (partial_index, partial_before, list_bounds) =
        partial_target.expect("precondition: must produce a bottom-clipped outline row");
    shell.read_with(cx, |s, _| {
        assert_eq!(s.state.current_page(), PhysicalPage(0));
    });
    let partial_id = ROW_IDS[partial_index];
    let click_point = gpui::point(
        partial_before.center().x,
        (partial_before.top() + list_bounds.bottom()) / 2.,
    );
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        visual.simulate_mouse_down(
            click_point,
            gpui::MouseButton::Left,
            gpui::Modifiers::default(),
        );
    }
    redraw(handle, cx);
    cx.test_window(handle).simulate_scheduled_frame();
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let during_hold = visual.debug_bounds(partial_id).unwrap();
        assert!(
            f32::from(during_hold.top() - partial_before.top()).abs() <= 1.,
            "pointer press on a bottom-clipped row must not scroll it out from under the cursor ({partial_before:?} vs {during_hold:?})"
        );
    }
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        visual.simulate_mouse_up(
            click_point,
            gpui::MouseButton::Left,
            gpui::Modifiers::default(),
        );
    }
    redraw(handle, cx);
    shell.read_with(cx, |s, _| {
        assert_eq!(
            s.state.current_page(),
            PhysicalPage(partial_index),
            "releasing pointer on bottom-clipped outline row must jump immediately"
        );
    });
    cx.test_window(handle).simulate_scheduled_frame();
    redraw(handle, cx);
    let mut visual = gpui::VisualTestContext::from_window(handle, cx);
    let list_after = visual.debug_bounds("aux-outline-list").unwrap();
    let partial_after = visual.debug_bounds(partial_id).unwrap();
    assert!(
        partial_after.top() >= list_after.top() - px(1.)
            && partial_after.bottom() <= list_after.bottom() + px(1.),
        "after jumping to a previously clipped chapter, the active row must scroll fully into view ({partial_after:?} vs {list_after:?})"
    );
}
