// Exercise the actual read -> structure -> single worker -> private preview path.
struct HomePreviewBackend {
    loaded: Option<DocumentGeneration>,
    removals: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}
impl ferrostage_pdf::raster::RasterBackend for HomePreviewBackend {
    fn probe(&mut self, bytes: Vec<u8>) -> Result<DocumentMetadata, ferrostage_pdf::PdfError> {
        let structure = ferrostage_pdf::extract_structure(&bytes)
            .map_err(|_| ferrostage_pdf::PdfError::Unreadable)?;
        Ok(DocumentMetadata {
            pages: structure
                .pages
                .iter()
                .map(|page| ferrostage_pdf::PageMetadata {
                    page: page.page,
                    width_points: page.geometry.visible_size().0,
                    height_points: page.geometry.visible_size().1,
                    rotation_degrees: page.geometry.rotation_degrees,
                    label: None,
                })
                .collect(),
        })
    }
    fn load(
        &mut self,
        generation: DocumentGeneration,
        bytes: Vec<u8>,
    ) -> Result<DocumentMetadata, ferrostage_pdf::PdfError> {
        self.loaded = Some(generation);
        self.probe(bytes)
    }
    fn render(
        &mut self,
        generation: DocumentGeneration,
        _: PhysicalPage,
        _: ferrostage_core::NormalizedRect,
        _: ferrostage_pdf::PixelSize,
    ) -> Result<ferrostage_core::BgraFrame, ferrostage_pdf::PdfError> {
        assert_eq!(self.loaded, Some(generation));
        Ok(ferrostage_core::BgraFrame::new(4, 3, 16, vec![255; 48]).unwrap())
    }
    fn remove(&mut self, generation: DocumentGeneration) {
        if self.loaded == Some(generation) {
            self.loaded = None;
        }
        self.removals
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}
fn settle_home_preview(shell: &Entity<Shell>, cx: &mut TestAppContext) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        cx.run_until_parked();
        shell.update(cx, |s, cx| s.poll_home_preview(cx));
        if shell.read_with(cx, |s, _| {
            s.home_preview.frame.is_some() || s.home_preview.error.is_some()
        }) {
            break;
        }
        assert!(Instant::now() < deadline, "preview did not complete");
        std::thread::sleep(Duration::from_millis(2));
    }
}
#[gpui::test]
fn home_preview_is_private_releases_candidate_and_only_open_imports(cx: &mut TestAppContext) {
    let (shell, handle) = input_presenter(cx);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pdf/raster.pdf");
    let removals = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let observed = removals.clone();
    let history = shell.update(cx, |s, cx| {
        s.renderer = Ok(RenderHandle::with_backend(
            move || {
                Box::new(HomePreviewBackend {
                    loaded: None,
                    removals: observed,
                })
            },
            ferrostage_render::CacheBudgets::default(),
        )
        .unwrap());
        s.settings.settings.general.recent_files = vec![
            path.to_string_lossy().into_owned(),
            "missing-preview.pdf".into(),
        ];
        cx.notify();
        s.settings.settings.general.clone()
    });
    redraw(handle, cx);
    click_control(handle, "recent-0", cx);
    settle_home_preview(&shell, cx);
    shell.read_with(cx, |s, cx| {
        assert!(s.home_preview.frame.is_some(), "{:?}", s.home_preview.error);
        assert!(s.home_preview_pending.is_none());
        assert_eq!(s.state.stage(), SessionStage::Idle);
        assert_eq!(s.state.generation(), DocumentGeneration(0));
        assert!(s.path.is_none() && s.workbench.document.is_none() && s.audience.is_none());
        assert!(s.snapshot.read(cx).visual.is_none());
        assert_eq!(s.settings.settings.general, history);
    });
    // An ordered worker acknowledgement proves the abort released the candidate.
    shell.read_with(cx, |s, _| {
        s.renderer
            .as_ref()
            .unwrap()
            .set_cache_budgets(ferrostage_render::CacheBudgets::default())
            .unwrap()
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap();
    });
    assert_eq!(removals.load(std::sync::atomic::Ordering::SeqCst), 1);
    cx.simulate_window_resize(handle, size(px(1600.), px(1000.)));
    redraw(handle, cx);
    click_control(handle, "recent-1", cx);
    shell.read_with(cx, |s, _| {
        assert!(
            s.home_preview.frame.is_none(),
            "old pixels must disappear immediately"
        )
    });
    settle_home_preview(&shell, cx);
    shell.read_with(cx, |s, _| {
        assert_eq!(s.home_preview.error, Some("home-preview-read-error"))
    });
    // Start two reads without waiting. Only the latest path may publish.
    shell.update(cx, |s, cx| {
        s.dispatch(Intent::HomePreview(path.clone()), cx);
        s.dispatch(
            Intent::HomePreview(PathBuf::from("missing-preview.pdf")),
            cx,
        );
    });
    settle_home_preview(&shell, cx);
    shell.read_with(cx, |s, _| {
        assert_eq!(
            s.home_preview.path,
            Some(PathBuf::from("missing-preview.pdf"))
        );
        assert!(s.home_preview.frame.is_none());
        assert_eq!(s.settings.settings.general, history);
    });
    shell.update(cx, |s, cx| {
        s.dispatch(Intent::HomePreview(path.clone()), cx)
    });
    settle_home_preview(&shell, cx);
    redraw(handle, cx);
    click_control(handle, "home-open-selected", cx);
    let deadline = Instant::now() + Duration::from_secs(5);
    while shell.read_with(cx, |s, _| s.state.stage() == SessionStage::Idle) {
        cx.run_until_parked();
        shell.update(cx, |s, cx| s.poll_import(cx));
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    shell.read_with(cx, |s, _| {
        assert_eq!(s.state.stage(), SessionStage::Ready);
        assert_eq!(s.path, Some(path));
        assert!(s.home_preview.path.is_none() && s.home_preview.frame.is_none());
        assert!(s.audience.is_none());
    });
}

#[gpui::test]
fn home_preview_clear_and_shutdown_cancel_foreground_reads(cx: &mut TestAppContext) {
    let (shell, _) = input_presenter(cx);
    shell.update(cx, |s, cx| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pdf/raster.pdf");
        s.settings.settings.general.recent_files = vec![path.to_string_lossy().into_owned()];
        s.renderer = Ok(RenderHandle::with_backend(
            || Box::new(SettingsBackend),
            ferrostage_render::CacheBudgets::default(),
        )
        .unwrap());
        s.select_home_preview(path, cx);
        assert!(s.home_preview_task.is_some());
        s.settings.settings.general.recent_files.clear();
        s.poll_home_preview(cx);
        assert!(s.home_preview.path.is_none());
        assert!(s.home_preview_task.is_none());
        s.stop_tasks("home preview test");
    });
    cx.run_until_parked();
    shell.read_with(cx, |s, _| assert!(s.home_preview_pending.is_none()));
}

#[gpui::test]
fn home_preview_failure_is_local_and_retry_is_keyboard_reachable(cx: &mut TestAppContext) {
    let (shell, handle) = input_presenter(cx);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pdf/raster.pdf");
    shell.update(cx, |s, cx| {
        s.settings.settings.general.recent_files = vec![path.to_string_lossy().into_owned()];
        s.renderer = Ok(RenderHandle::with_backend(
            || Box::new(SettingsBackend),
            ferrostage_render::CacheBudgets::default(),
        )
        .unwrap());
        s.poll_home_preview(cx);
    });
    settle_home_preview(&shell, cx);
    let token = shell.read_with(cx, |s, _| {
        assert_eq!(s.home_preview.error, Some("home-preview-invalid"));
        assert!(s.home_preview_pending.is_none() && s.error.is_none() && s.path.is_none());
        s.home_preview.token
    });
    cx.simulate_window_resize(handle, size(px(320.), px(240.)));
    handle
        .update(cx, |_, window, _| window.activate_window())
        .unwrap();
    redraw(handle, cx);
    for id in [
        "settings",
        "displays",
        "welcome-open",
        "recent-0",
        "home-open-selected",
        "home-preview-retry",
    ] {
        cx.simulate_keystrokes(handle, "tab");
        cx.run_until_parked();
        cx.test_window(handle).simulate_scheduled_frame();
        redraw(handle, cx);
        cx.run_until_parked();
        cx.test_window(handle).simulate_scheduled_frame();
        redraw(handle, cx);
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let control = visual.debug_bounds(id).unwrap();
        assert!(
            control.top() >= px(0.) && control.bottom() <= px(240.),
            "{id}: {control:?}"
        );
    }
    cx.simulate_keystrokes(handle, "enter");
    settle_home_preview(&shell, cx);
    shell.read_with(cx, |s, _| assert!(s.home_preview.token > token));
}

#[gpui::test]
fn home_error_banner_is_pinned_above_the_fold(cx: &mut TestAppContext) {
    let (shell, handle) = input_presenter(cx);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pdf/raster.pdf");
    shell.update(cx, |s, cx| {
        s.settings.settings.general.recent_files = vec![path.to_string_lossy().into_owned()];
        s.error = Some("cannot open missing pdf".into());
        cx.notify();
    });
    cx.simulate_window_resize(handle, size(px(1280.), px(860.)));
    redraw(handle, cx);
    let mut visual = gpui::VisualTestContext::from_window(handle, cx);
    let banner = visual.debug_bounds("presenter-error").unwrap();
    let history = visual.debug_bounds("home-history").unwrap();
    assert!(
        banner.top() >= px(0.) && banner.bottom() <= px(860.) && banner.bottom() <= history.top(),
        "home error banner must stay visible above home cards: {banner:?} vs {history:?}"
    );
}

#[gpui::test]
fn home_recent_rows_distinguish_same_leaf_paths_use_3px_bar_and_keep_full_paths(
    cx: &mut TestAppContext,
) {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pdf/raster.pdf");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp_root = std::env::temp_dir().join(format!(
        "ferrostage-t28-recent-{}-{}",
        std::process::id(),
        stamp
    ));
    let alpha_dir = temp_root.join("shared-org").join("project-alpha").join("out");
    let beta_dir = temp_root.join("shared-org").join("project-beta").join("out");
    std::fs::create_dir_all(&alpha_dir).unwrap();
    std::fs::create_dir_all(&beta_dir).unwrap();
    let alpha_pdf = alpha_dir.join("slides.pdf");
    let beta_pdf = beta_dir.join("slides.pdf");
    std::fs::copy(&fixture, &alpha_pdf).unwrap();
    std::fs::copy(&fixture, &beta_pdf).unwrap();
    struct TempGuard(PathBuf);
    impl Drop for TempGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _guard = TempGuard(temp_root);

    let (shell, handle) = input_presenter(cx);
    let alpha_str = alpha_pdf.to_string_lossy().into_owned();
    let beta_str = beta_pdf.to_string_lossy().into_owned();
    let third_str = "/talks/archive/client-c/build/deck.pdf".to_owned();
    shell.update(cx, |s, cx| {
        s.renderer = Ok(RenderHandle::with_backend(
            || {
                Box::new(HomePreviewBackend {
                    loaded: None,
                    removals: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
                })
            },
            ferrostage_render::CacheBudgets::default(),
        )
        .unwrap());
        s.settings.settings.general.recent_files = vec![
            alpha_str.clone(),
            beta_str.clone(),
            third_str.clone(),
        ];
        cx.notify();
    });
    cx.simulate_window_resize(handle, size(px(1280.), px(800.)));
    redraw(handle, cx);
    let presenter = handle.downcast::<Presenter>().unwrap();

    // 1. Rendered recent list distinguishes same-name + same-leaf-directory projects
    //    without mutating raw import paths or accessible labels.
    let probe = presenter
        .update(cx, |view, window, _| view.home_recent_display_probe(window))
        .unwrap();
    assert_eq!(probe.len(), 3);
    assert_eq!(probe[0].filename, "slides.pdf");
    assert_eq!(probe[1].filename, "slides.pdf");
    assert_eq!(probe[2].filename, "deck.pdf");
    assert_ne!(probe[0].displayed_parent, probe[1].displayed_parent);
    assert!(
        probe[0].displayed_parent.contains("project-alpha")
            && probe[0].displayed_parent.ends_with("out"),
        "expected project-alpha/out suffix, got {}",
        probe[0].displayed_parent
    );
    assert!(
        probe[1].displayed_parent.contains("project-beta")
            && probe[1].displayed_parent.ends_with("out"),
        "expected project-beta/out suffix, got {}",
        probe[1].displayed_parent
    );
    assert_eq!(probe[2].displayed_parent, "…/build");
    assert_eq!(probe[0].raw_path, alpha_str);
    assert_eq!(probe[1].raw_path, beta_str);
    assert!(probe[0].aria_label.contains(&alpha_str));
    assert!(probe[1].aria_label.contains(&beta_str));

    // 2. Fixed 3px left selection bar slot never shifts row text when selection moves.
    let (name0_before, name1_before) = {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let ind0 = visual.debug_bounds("recent-0-indicator").unwrap();
        let ind1 = visual.debug_bounds("recent-1-indicator").unwrap();
        assert_eq!(ind0.size.width, px(3.));
        assert_eq!(ind1.size.width, px(3.));
        assert!(visual.debug_bounds("recent-0-selected").is_none());
        assert!(visual.debug_bounds("recent-1-selected").is_none());
        (
            visual.debug_bounds("recent-0-name").unwrap().left(),
            visual.debug_bounds("recent-1-name").unwrap().left(),
        )
    };

    click_control(handle, "recent-0", cx);
    settle_home_preview(&shell, cx);
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let sel0 = visual.debug_bounds("recent-0-selected").unwrap();
        assert_eq!(sel0.size.width, px(3.));
        assert!(visual.debug_bounds("recent-1-selected").is_none());
        assert_eq!(visual.debug_bounds("recent-0-name").unwrap().left(), name0_before);
        assert_eq!(visual.debug_bounds("recent-1-name").unwrap().left(), name1_before);
        assert!(visual.debug_bounds("home-open-selected").is_some());
    }

    // 3. Single primary CTA rule: while a preview is selected, Open Selected is
    //    Primary and Open PDF demotes to Utility.
    assert_eq!(
        crate::presenter::button_kind(&Intent::Import(beta_pdf.clone()), true, false),
        crate::theme::ButtonKind::Primary
    );
    assert_eq!(
        crate::presenter::button_kind(&Intent::Open, false, false),
        crate::theme::ButtonKind::Utility
    );

    // 4. Narrow viewport keeps suffixes distinguishing and Tab focus reveals full path.
    cx.simulate_window_resize(handle, size(px(320.), px(240.)));
    handle
        .update(cx, |_, window, _| window.activate_window())
        .unwrap();
    redraw(handle, cx);
    let narrow_probe = presenter
        .update(cx, |view, window, _| view.home_recent_display_probe(window))
        .unwrap();
    assert_ne!(
        narrow_probe[0].displayed_parent,
        narrow_probe[1].displayed_parent
    );
    assert_eq!(narrow_probe[0].raw_path, alpha_str);
    assert_eq!(narrow_probe[1].raw_path, beta_str);
    // Focus is currently on `recent-0` from the click above; one Tab moves focus
    // to `recent-1` and reveals the untouched full path disclosure at 320x240.
    cx.simulate_keystrokes(handle, "tab");
    cx.run_until_parked();
    cx.test_window(handle).simulate_scheduled_frame();
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let full_path = visual.debug_bounds("recent-full-path").unwrap();
        assert!(
            full_path.left() >= px(0.) && full_path.right() <= px(320.),
            "narrow full-path disclosure must stay within 320px: {full_path:?}"
        );
    }

    // 5. Selecting recent-1 and clicking Open Selected imports the untouched full beta path.
    cx.simulate_window_resize(handle, size(px(1280.), px(800.)));
    redraw(handle, cx);
    click_control(handle, "recent-1", cx);
    settle_home_preview(&shell, cx);
    redraw(handle, cx);
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        assert!(visual.debug_bounds("recent-0-selected").is_none());
        assert_eq!(
            visual.debug_bounds("recent-1-selected").unwrap().size.width,
            px(3.)
        );
    }
    click_control(handle, "home-open-selected", cx);
    let deadline = Instant::now() + Duration::from_secs(5);
    while shell.read_with(cx, |s, _| s.state.stage() == SessionStage::Idle) {
        cx.run_until_parked();
        shell.update(cx, |s, cx| s.poll_import(cx));
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    shell.read_with(cx, |s, _| {
        assert_eq!(s.state.stage(), SessionStage::Ready);
        assert_eq!(s.path.as_ref(), Some(&beta_pdf));
    });
}

#[gpui::test]
fn home_preparation_status_row_is_compact_middot_free_and_honest(cx: &mut TestAppContext) {
    let (shell, handle) = input_presenter(cx);
    let presenter = handle.downcast::<Presenter>().unwrap();
    for language in ["zh-CN", "en-US"] {
        for mode in [
            ferrostage_settings::StartMode::Dual,
            ferrostage_settings::StartMode::DualNotes,
            ferrostage_settings::StartMode::Single,
        ] {
            shell.update(cx, |s, cx| {
                s.locale = crate::locale::Locale::new(language);
                s.monitors = vec![test_monitor()];
                s.settings.settings.display.start_mode = mode;
                cx.notify();
            });
            cx.simulate_window_resize(handle, size(px(1440.), px(900.)));
            redraw(handle, cx);
            let prep_probe = presenter.read_with(cx, |view, _| view.home_preparation_probe()).unwrap();
            for text in [
                prep_probe.target_label.as_str(),
                prep_probe.target_primary.as_str(),
                prep_probe.target_mode.as_deref().unwrap_or(""),
                prep_probe.start_mode_label.as_str(),
                prep_probe.start_mode_value.as_str(),
            ] {
                assert!(
                    !text.contains('·'),
                    "home preparation must not display middot separators ({language}, {mode:?}): {text}"
                );
                assert!(
                    !text.contains("演示中") && !text.contains("Presenting") && !text.contains("已绘制") && !text.contains("Drawn"),
                    "home preparation must never claim live projection ({language}, {mode:?}): {text}"
                );
            }
            assert!(prep_probe.target_mode.is_some());
            let mut visual = gpui::VisualTestContext::from_window(handle, cx);
            let content = visual.debug_bounds("home-content").unwrap();
            let prep = visual.debug_bounds("home-preparation").unwrap();
            let target_label = visual.debug_bounds("home-configured-target-label").unwrap();
            let target_value = visual.debug_bounds("home-configured-target").unwrap();
            let mode_label = visual.debug_bounds("home-start-mode-label").unwrap();
            let mode_value = visual.debug_bounds("home-start-mode-value").unwrap();
            assert!(
                prep.size.width < content.size.width,
                "wide home preparation should be compact instead of full-width empty card: {prep:?} vs {content:?}"
            );
            for inner in [target_label, target_value, mode_label, mode_value] {
                assert!(
                    inner.left() >= prep.left()
                        && inner.right() <= prep.right()
                        && inner.top() >= prep.top()
                        && inner.bottom() <= prep.bottom(),
                    "key-value part {inner:?} must stay inside home-preparation {prep:?}"
                );
            }
        }
    }
}

#[gpui::test]
fn home_brand_stays_visible_with_selector_and_single_primary_cta(cx: &mut TestAppContext) {
    let (shell, handle) = input_presenter(cx);
    for (w, h) in [(1280., 800.), (320., 240.)] {
        cx.simulate_window_resize(handle, size(px(w), px(h)));
        redraw(handle, cx);
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        let content = visual.debug_bounds("home-content").unwrap();
        let brand = visual.debug_bounds("home-brand").unwrap();
        let history = visual.debug_bounds("home-history").unwrap();
        assert!((brand.left() - content.left()).abs() <= px(2.));
        assert!(brand.bottom() <= history.top());
        assert!(visual.debug_bounds("welcome-open").is_some());
        assert!(visual.debug_bounds("home-open-selected").is_none());
    }

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pdf/raster.pdf");
    shell.update(cx, |s, cx| {
        s.settings.settings.general.recent_files = vec![path.to_string_lossy().into_owned()];
        s.poll_home_preview(cx);
        cx.notify();
    });
    cx.simulate_window_resize(handle, size(px(1280.), px(800.)));
    redraw(handle, cx);
    let mut visual = gpui::VisualTestContext::from_window(handle, cx);
    assert!(visual.debug_bounds("home-brand").is_some());
    assert!(visual.debug_bounds("home-open-selected").is_some());
    assert!(visual.debug_bounds("welcome-open").is_some());
    shell.read_with(cx, |s, _| {
        assert!(s.home_preview.path.is_some());
    });
}

#[gpui::test]
fn home_small_window_keeps_open_selected_visible_and_supports_double_click_open(
    cx: &mut TestAppContext,
) {
    let save_fixture = SaveFixture::new();
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pdf/raster.pdf");
    let (shell, handle) = input_presenter(cx);
    shell.update(cx, |s, cx| {
        s.store = save_fixture.store();
        s.renderer = Ok(RenderHandle::with_backend(
            || {
                Box::new(HomePreviewBackend {
                    loaded: None,
                    removals: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
                })
            },
            ferrostage_render::CacheBudgets::default(),
        )
        .unwrap());
        s.settings.settings.general.recent_files = vec![
            fixture.to_string_lossy().into_owned(),
            r"D:\Talks\notes.pdf".into(),
            r"D:\Archive\deck.pdf".into(),
        ];
        s.poll_home_preview(cx);
        cx.notify();
    });
    settle_home_preview(&shell, cx);

    for language in ["zh-CN", "en-US"] {
        shell.update(cx, |s, cx| {
            s.locale = crate::locale::Locale::new(language);
            cx.notify();
        });

        // 1. Half-screen small window (960x680) stays 2-column with primary CTA visible above the fold.
        cx.simulate_window_resize(handle, size(px(960.), px(680.)));
        redraw(handle, cx);
        {
            let mut visual = gpui::VisualTestContext::from_window(handle, cx);
            let history = visual.debug_bounds("home-history").unwrap();
            let preview = visual.debug_bounds("home-preview").unwrap();
            let header = visual.debug_bounds("home-preview-header").unwrap();
            let open = visual.debug_bounds("home-open-selected").unwrap();
            let image = visual.debug_bounds("home-preview-image").unwrap();
            assert_eq!(history.top(), preview.top());
            assert!(history.right() + px(16.) <= preview.left());
            assert!(
                open.top() >= header.top() && open.bottom() <= header.bottom(),
                "{language} 960x680: open CTA must sit inside preview header: open={open:?} header={header:?}"
            );
            assert!(
                open.bottom() <= image.top(),
                "{language} 960x680: open CTA must sit above thumbnail: open={open:?} image={image:?}"
            );
            assert!(
                open.top() >= px(0.) && open.bottom() <= px(680.),
                "{language} 960x680: open CTA must be visible without scrolling: {open:?}"
            );
            assert!(visual.debug_bounds("home-scroll-indicator").is_some());
        }

        // 2. Stacked small window (800x600) keeps primary CTA visible above the fold without scrolling.
        cx.simulate_window_resize(handle, size(px(800.), px(600.)));
        redraw(handle, cx);
        {
            let mut visual = gpui::VisualTestContext::from_window(handle, cx);
            let history = visual.debug_bounds("home-history").unwrap();
            let preview = visual.debug_bounds("home-preview").unwrap();
            let open = visual.debug_bounds("home-open-selected").unwrap();
            let image = visual.debug_bounds("home-preview-image").unwrap();
            assert!(preview.top() >= history.bottom() + px(16.));
            assert!(open.bottom() <= image.top());
            assert!(
                open.top() >= px(0.) && open.bottom() <= px(600.),
                "{language} 800x600: stacked open CTA must stay visible without scrolling: {open:?}"
            );
        }
    }

    // 3. Single click previews only; left double-click on recent-0 imports directly.
    click_control(handle, "recent-1", cx);
    settle_home_preview(&shell, cx);
    shell.read_with(cx, |s, _| {
        assert_eq!(s.state.stage(), SessionStage::Idle);
        assert_eq!(
            s.home_preview.path.as_deref(),
            Some(std::path::Path::new(r"D:\Talks\notes.pdf"))
        );
    });
    redraw(handle, cx);
    let target = {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        visual.debug_bounds("recent-0").unwrap().center()
    };
    {
        let mut visual = gpui::VisualTestContext::from_window(handle, cx);
        visual.simulate_event(gpui::MouseDownEvent {
            button: gpui::MouseButton::Left,
            position: target,
            modifiers: gpui::Modifiers::default(),
            click_count: 2,
            first_mouse: false,
        });
        visual.simulate_event(gpui::MouseUpEvent {
            button: gpui::MouseButton::Left,
            position: target,
            modifiers: gpui::Modifiers::default(),
            click_count: 2,
        });
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while shell.read_with(cx, |s, _| s.state.stage() == SessionStage::Idle) {
        cx.run_until_parked();
        shell.update(cx, |s, cx| s.poll_import(cx));
        assert!(Instant::now() < deadline, "double-click import did not finish");
        std::thread::sleep(Duration::from_millis(2));
    }
    shell.read_with(cx, |s, _| {
        assert_eq!(s.state.stage(), SessionStage::Ready);
        assert_eq!(s.path.as_ref(), Some(&fixture));
    });
}
