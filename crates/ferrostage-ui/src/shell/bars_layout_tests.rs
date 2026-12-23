fn assert_uniform_face_heights(
    visual: &mut gpui::VisualTestContext,
    pairs: &[(&'static str, &'static str)],
    expected_min_face: f32,
    expected_exact_at_default: bool,
    context: &str,
) -> (f32, f32) {
    let mut min_h = f32::INFINITY;
    let mut max_h = f32::NEG_INFINITY;
    let mut details = Vec::new();
    for &(id, face_selector) in pairs {
        let face = visual
            .debug_bounds(face_selector)
            .unwrap_or_else(|| panic!("{context}: missing face `{face_selector}`"));
        let outer = visual
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("{context}: missing outer control `{id}`"));
        let face_h = f32::from(face.size.height);
        let outer_h = f32::from(outer.size.height);
        let focus_inset = (crate::theme::FOCUS_WIDTH + crate::theme::FOCUS_GAP) * 2.0;
        assert!(
            face_h >= expected_min_face - 0.5,
            "{context}: `{face_selector}` height {face_h} < {expected_min_face}"
        );
        if expected_exact_at_default {
            assert!(
                (face_h - crate::theme::CONTROL).abs() <= 1.0,
                "{context}: `{face_selector}` height {face_h} must match 44px CONTROL"
            );
        }
        assert!(
            (outer_h - (face_h + focus_inset)).abs() <= 1.0,
            "{context}: `{id}` outer height {outer_h} must equal face {face_h} + focus inset {focus_inset}"
        );
        min_h = min_h.min(face_h);
        max_h = max_h.max(face_h);
        details.push(format!("{id}={face_h:.2}"));
    }
    assert!(
        max_h - min_h <= 1.0,
        "{context}: same-row face height variance {:.2}px > 1px ({})",
        max_h - min_h,
        details.join(", ")
    );
    (min_h, max_h)
}

fn second_test_monitor() -> MonitorInfo {
    let mut monitor = test_monitor();
    monitor.id = MonitorId("headless-audience-display".into());
    monitor.name = "Audience display".into();
    monitor.connection_name = "test-display-2".into();
    monitor.position = (1920, 0);
    monitor.is_primary = false;
    monitor
}

#[gpui::test]
fn bottom_bar_button_faces_align_at_44px_across_all_three_states(cx: &mut TestAppContext) {
    let (shell, handle) = startable_fixture(cx);
    cx.test_window(handle)
        .simulate_resize(size(px(1800.), px(900.)));
    redraw(handle, cx);

    // 1) Normal Ready
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert_uniform_face_heights(
            &mut visual,
            &[
                ("start", "start-face"),
                ("start-mode", "start-mode-face"),
                ("previous", "previous-face"),
                ("workbench-progress", "workbench-progress-face"),
                ("next", "next-face"),
                ("black", "black-face"),
                ("white", "white-face"),
                ("laser", "laser-face"),
                ("pen", "pen-face"),
                ("highlighter", "highlighter-face"),
                ("eraser", "eraser-face"),
                ("clear-strokes", "clear-strokes-face"),
            ],
            crate::theme::CONTROL,
            true,
            "normal-ready",
        );
    }

    // 2) Resumable Ready
    interrupt(&shell, 754, cx);
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert_uniform_face_heights(
            &mut visual,
            &[
                ("start-resume", "start-resume-face"),
                ("start-restart", "start-restart-face"),
                ("start-mode", "start-mode-face"),
                ("previous", "previous-face"),
                ("workbench-progress", "workbench-progress-face"),
                ("next", "next-face"),
                ("black", "black-face"),
                ("white", "white-face"),
                ("laser", "laser-face"),
                ("pen", "pen-face"),
                ("highlighter", "highlighter-face"),
                ("eraser", "eraser-face"),
                ("clear-strokes", "clear-strokes-face"),
            ],
            crate::theme::CONTROL,
            true,
            "resumable-ready",
        );
        for (face_id, detail_id) in [
            ("start-resume-face", "start-resume-detail"),
            ("start-restart-face", "start-restart-detail"),
        ] {
            let face = visual.debug_bounds(face_id).unwrap();
            let detail = visual.debug_bounds(detail_id).unwrap();
            assert!(
                detail.top() >= face.top() && detail.bottom() <= face.bottom(),
                "default font: `{detail_id}` {detail:?} clipped outside `{face_id}` {face:?}"
            );
        }
    }

    // 3) Presenting
    shell.update(cx, |shell, cx| {
        shell
            .state
            .apply_at(
                Command::StartPresentation {
                    audience_available: true,
                },
                Instant::now(),
            )
            .unwrap();
        cx.notify();
    });
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert_uniform_face_heights(
            &mut visual,
            &[
                ("stop", "stop-face"),
                ("previous", "previous-face"),
                ("workbench-progress", "workbench-progress-face"),
                ("next", "next-face"),
                ("black", "black-face"),
                ("white", "white-face"),
                ("laser", "laser-face"),
                ("drawing-tools", "drawing-tools-face"),
            ],
            crate::theme::CONTROL,
            true,
            "presenting",
        );
    }
}

#[gpui::test]
fn bottom_bar_expands_evenly_under_large_font_without_clipping_resumable_labels(
    cx: &mut TestAppContext,
) {
    let (shell, handle) = startable_fixture(cx);
    cx.test_window(handle)
        .simulate_resize(size(px(2200.), px(1000.)));
    interrupt(&shell, 754, cx);

    for language in ["zh-CN", "en-US"] {
        shell.update(cx, |shell, cx| {
            shell.locale = crate::locale::Locale::new(language);
            shell.settings.settings.general.ui_font_size = 24;
            cx.notify();
        });
        redraw(handle, cx);
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let (min_h, _max_h) = assert_uniform_face_heights(
            &mut visual,
            &[
                ("start-resume", "start-resume-face"),
                ("start-restart", "start-restart-face"),
                ("start-mode", "start-mode-face"),
                ("previous", "previous-face"),
                ("workbench-progress", "workbench-progress-face"),
                ("next", "next-face"),
                ("black", "black-face"),
                ("white", "white-face"),
                ("laser", "laser-face"),
                ("pen", "pen-face"),
                ("highlighter", "highlighter-face"),
                ("eraser", "eraser-face"),
                ("clear-strokes", "clear-strokes-face"),
            ],
            crate::theme::CONTROL,
            false,
            &format!("large-font-{language}"),
        );
        assert!(
            min_h > crate::theme::CONTROL,
            "{language}: large font (24px) must expand resumable row above 44px, got {min_h}"
        );
        for (face_id, detail_id) in [
            ("start-resume-face", "start-resume-detail"),
            ("start-restart-face", "start-restart-detail"),
        ] {
            let face = visual.debug_bounds(face_id).unwrap();
            let detail = visual.debug_bounds(detail_id).unwrap();
            assert!(
                detail.top() >= face.top() && detail.bottom() <= face.bottom(),
                "{language} large font: `{detail_id}` {detail:?} clipped outside `{face_id}` {face:?}"
            );
        }
    }
}

#[gpui::test]
fn missing_audience_shows_nearby_displays_shortcut_for_mouse_and_keyboard_and_hides_when_resolved(
    cx: &mut TestAppContext,
) {
    let (shell, handle) = workbench_fixture(cx);
    let primary = test_monitor();
    let secondary = second_test_monitor();

    let configure_missing_audience = |shell: &mut Shell, cx: &mut Context<Shell>| {
        let display_id = u64::from(cx.displays().first().unwrap().id());
        shell.test_topology = true;
        shell.monitors = vec![primary.clone(), secondary.clone()];
        shell.mapped = Ok(BTreeMap::from([
            (primary.id.clone(), display_id),
            (secondary.id.clone(), display_id + 1),
        ]));
        shell.settings.settings.display.start_mode = ferrostage_settings::StartMode::Dual;
        shell.settings.settings.display.monitors = vec![
            ferrostage_settings::MonitorBinding {
                id: primary.id.0.clone(),
                friendly_name: primary.name.clone(),
                role: ferrostage_core::MonitorRole::Presenter,
                source_occurrence: None,
            },
            ferrostage_settings::MonitorBinding {
                id: secondary.id.0.clone(),
                friendly_name: secondary.name.clone(),
                role: ferrostage_core::MonitorRole::None,
                source_occurrence: None,
            },
        ];
    };

    // Two monitors attached, presenter assigned, audience intentionally unassigned -> NoAudience.
    shell.update(cx, |shell, cx| {
        configure_missing_audience(shell, cx);
        cx.notify();
    });
    cx.test_window(handle)
        .simulate_resize(size(px(1400.), px(900.)));
    handle
        .update(cx, |_, window, _| window.activate_window())
        .unwrap();
    redraw(handle, cx);

    // Shortcut appears directly beside start-reason in Ready when NoAudience disables Start.
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let reason = visual
            .debug_bounds("start-reason")
            .expect("disabled reason visible");
        let shortcut = visual
            .debug_bounds("bottom-bar-displays-shortcut")
            .expect("nearby Displays shortcut visible");
        assert!(same_row(reason.center().y, shortcut.center().y));
        assert!(reason.right() <= shortcut.left());
    }

    // Non-audience disable reasons (e.g. busy loading) must not show the missing-audience shortcut.
    shell.update(cx, |shell, cx| {
        shell.loading = true;
        cx.notify();
    });
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("start-reason").is_some());
        assert!(visual.debug_bounds("bottom-bar-displays-shortcut").is_none());
    }
    shell.update(cx, |shell, cx| {
        shell.loading = false;
        cx.notify();
    });
    redraw(handle, cx);

    // Real mouse click opens Displays modal.
    click_control(handle, "bottom-bar-displays-shortcut", cx);
    shell.update(cx, |shell, cx| shell.poll_focus(cx));
    cx.run_until_parked();
    shell.read_with(cx, |shell, _| {
        assert!(matches!(shell.modal, Some(Modal::Displays(_))));
    });

    // Close modal and verify real keyboard navigation + activation (Enter and Space).
    for activation_key in ["enter", "space"] {
        shell.update(cx, |shell, cx| {
            shell.modal = None;
            configure_missing_audience(shell, cx);
            cx.notify();
        });
        redraw(handle, cx);

        let presenter = handle.downcast::<Presenter>().unwrap();
        let mut reached = false;
        for _ in 0..48 {
            cx.simulate_keystrokes(handle, "tab");
            redraw(handle, cx);
            let focused = presenter
                .update(cx, |view, window, _| view.displays_shortcut_focused(window))
                .unwrap();
            if focused {
                reached = true;
                break;
            }
        }
        assert!(
            reached,
            "Tab navigation must reach bottom-bar-displays-shortcut before `{activation_key}`"
        );
        cx.simulate_keystrokes(handle, activation_key);
        shell.update(cx, |shell, cx| shell.poll_focus(cx));
        cx.run_until_parked();
        shell.read_with(cx, |shell, _| {
            assert!(
                matches!(shell.modal, Some(Modal::Displays(_))),
                "`{activation_key}` on focused shortcut must open Displays"
            );
        });
    }

    // Close modal, then resolve via StartMode::Single -> both reason and shortcut hide.
    shell.update(cx, |shell, cx| {
        shell.modal = None;
        configure_missing_audience(shell, cx);
        shell.settings.settings.display.start_mode = ferrostage_settings::StartMode::Single;
        cx.notify();
    });
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("start-reason").is_none());
        assert!(visual.debug_bounds("bottom-bar-displays-shortcut").is_none());
    }

    // Return to Dual with no audience -> both reappear.
    shell.update(cx, |shell, cx| {
        shell.settings.settings.display.start_mode = ferrostage_settings::StartMode::Dual;
        cx.notify();
    });
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("start-reason").is_some());
        assert!(visual.debug_bounds("bottom-bar-displays-shortcut").is_some());
    }

    // Assign audience display -> Start becomes enabled and both hide.
    shell.update(cx, |shell, cx| {
        shell.settings.settings.display.monitors[1].role = ferrostage_core::MonitorRole::Audience;
        assert_eq!(shell.start_reason(), None);
        cx.notify();
    });
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("start-reason").is_none());
        assert!(visual.debug_bounds("bottom-bar-displays-shortcut").is_none());
    }

    // Presenting always keeps both hidden even if bindings change.
    shell.update(cx, |shell, cx| {
        shell.settings.settings.display.monitors[1].role = ferrostage_core::MonitorRole::None;
        shell
            .state
            .apply_at(
                Command::StartPresentation {
                    audience_available: true,
                },
                Instant::now(),
            )
            .unwrap();
        cx.notify();
    });
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("start-reason").is_none());
        assert!(visual.debug_bounds("bottom-bar-displays-shortcut").is_none());
    }
}

#[gpui::test]
fn blank_swatches_and_top_command_bar_keep_symmetry_and_hierarchy_across_themes(
    cx: &mut TestAppContext,
) {
    use ferrostage_settings::Theme;

    let (shell, handle) = workbench_fixture(cx);
    cx.test_window(handle)
        .simulate_resize(size(px(1600.), px(900.)));

    for theme in [Theme::Light, Theme::Dark, Theme::Black] {
        shell.update(cx, |shell, cx| {
            shell.settings.settings.general.theme = theme;
            cx.notify();
        });
        redraw(handle, cx);

        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let black_before = visual.debug_bounds("black").unwrap();
        let white_before = visual.debug_bounds("white").unwrap();
        let group_before = visual.debug_bounds("blanking-group").unwrap();
        let black_swatch = visual
            .debug_bounds("black-swatch")
            .expect("black swatch rendered");
        let white_swatch = visual
            .debug_bounds("white-swatch")
            .expect("white swatch rendered");
        assert_eq!(
            black_swatch.size, white_swatch.size,
            "{theme:?}: black and white swatches must stay symmetric"
        );
        assert_eq!(black_swatch.size.width, black_swatch.size.height);

        // Top command bar hierarchy: document control | divider | global utility group + timer readout.
        let doc_btn = visual.debug_bounds("document-options").unwrap();
        let divider = visual.debug_bounds("presenter-actions-divider").unwrap();
        let util_group = visual
            .debug_bounds("presenter-utility-group")
            .expect("global utility group rendered");
        let timer_readout = visual
            .debug_bounds("timer-readout")
            .expect("timer readout rendered");
        let clock = visual.debug_bounds("presenter-clock").unwrap();
        assert!(doc_btn.right() <= divider.left());
        assert!(divider.right() <= util_group.left());
        assert!(clock.right() <= timer_readout.left());
        assert!(timer_readout.right() <= doc_btn.left());

        // Selecting black then white marks selection without shifting width.
        click_control(handle, "black", cx);
        redraw(handle, cx);
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("black-selected").is_some());
        assert!(visual.debug_bounds("white-selected").is_none());
        assert_eq!(visual.debug_bounds("black").unwrap().size, black_before.size);
        assert_eq!(visual.debug_bounds("white").unwrap().size, white_before.size);
        assert_eq!(
            visual.debug_bounds("blanking-group").unwrap().size,
            group_before.size
        );

        click_control(handle, "white", cx);
        redraw(handle, cx);
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("white-selected").is_some());
        assert!(visual.debug_bounds("black-selected").is_none());
        assert_eq!(visual.debug_bounds("black").unwrap().size, black_before.size);
        assert_eq!(visual.debug_bounds("white").unwrap().size, white_before.size);
        assert_eq!(
            visual.debug_bounds("blanking-group").unwrap().size,
            group_before.size
        );

        // Toggle off before next theme.
        click_control(handle, "white", cx);
        redraw(handle, cx);
    }

    // Presenting places timer pause/reset in a unified timer-controls group beside timer-readout.
    shell.update(cx, |shell, cx| {
        shell
            .state
            .apply_at(
                Command::StartPresentation {
                    audience_available: true,
                },
                Instant::now(),
            )
            .unwrap();
        cx.notify();
    });
    redraw(handle, cx);
    let mut visual = gpui::VisualTestContext::from_window(handle, cx);
    let readout = visual.debug_bounds("timer-readout").unwrap();
    let controls = visual
        .debug_bounds("timer-controls")
        .expect("timer controls group rendered in Presenting");
    assert!(readout.right() <= controls.left());
}
