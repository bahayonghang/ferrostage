mod crop;
mod font_search;
mod home_view;
pub(crate) mod layout_navigation;
pub(crate) mod material;
mod number_input;
mod page_browser;
mod projection_status;
mod scroll_reveal;
mod settings_view;
mod start_mode;
pub(crate) mod titlebar;
mod utility_menu;
mod workbench_view;
use crate::{
    actions::{self, Intent},
    shell::{Modal, Shell},
    theme::{self, Palette},
};
use ferrostage_core::SessionStage;
use gpui::{
    AccessibleAction, Context, Div, ExternalPaths, FocusHandle, Render, Role, SharedString,
    Stateful, WeakEntity, Window, WindowAppearance, div, prelude::*, px, rgb,
};
use scroll_reveal::ScrollReveal;
#[cfg(all(test, feature = "test-support"))]
pub(crate) use workbench_view::TimerPhase;

/// Drawing data, captured before open_window synchronously draws its first
/// frame. Rendering never leases the controller that may be opening this view.
pub(crate) struct PresenterData {
    locale: crate::locale::Locale,
    theme: ferrostage_settings::Theme,
    backdrop: ferrostage_settings::Backdrop,
    #[cfg(all(test, feature = "test-support"))]
    material_host: Option<material::MaterialHostOverride>,
    typography: theme::Typography,
    stage: SessionStage,
    filename: String,
    modal: Option<Modal>,
    browser: Option<page_browser::BrowserData>,
    layout_menu: Option<layout_navigation::LayoutMenuData>,
    crop: Option<crate::shell::crop::CropPreview>,
    needs_crop_confirmation: bool,
    held_crop_reload: bool,
    utility_menu: Option<bool>,
    number_focus: FocusHandle,
    font_search_focus: FocusHandle,
    displays: Option<crate::display_settings::DisplayPanel>,
    error: Option<String>,
    /// The shown error is an event message that `Intent::DismissError` clears.
    error_dismissible: bool,
    shell_warnings: Vec<String>,
    document_warnings: Vec<(String, String)>,
    start_reason: Option<String>,
    start_needs_displays: bool,
    projection: Option<crate::shell::projection_status::ProjectionStatus>,
    configured_target: String,
    home_preview: crate::shell::home_preview::HomePreview,
    return_attempt: Option<std::rc::Rc<()>>,
    start_mode: ferrostage_settings::StartMode,
    start_menu: bool,
    loading: bool,
    busy: bool,
    can_open: bool,
    dirty: bool,
    save_error: Option<String>,
    #[cfg(all(test, feature = "test-support"))]
    pages: usize,
    recent: Vec<RecentFile>,
    workbench: workbench_view::WorkbenchData,
    preferences: settings_view::SettingsData,
    staging: Option<crate::shell::reload::PresenterStaging>,
}

struct RecentFile {
    path: String,
    last_opened: String,
}

impl PresenterData {
    pub(crate) fn from_shell(shell: &Shell) -> Self {
        Self {
            locale: shell.locale,
            theme: shell.settings.settings.general.theme,
            backdrop: shell.settings.settings.general.backdrop,
            #[cfg(all(test, feature = "test-support"))]
            material_host: shell.material_host_override,
            typography: theme::Typography::resolve(
                &shell.settings.settings.general,
                &shell.ui_fonts,
            ),
            staging: shell.presenter_staging(),
            #[cfg(all(test, feature = "test-support"))]
            pages: shell.state.page_count(),
            stage: shell.state.stage(),
            filename: shell
                .path
                .as_ref()
                .and_then(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "FerroStage".into()),
            modal: shell.modal.clone(),
            browser: page_browser::BrowserData::from_shell(shell),
            layout_menu: layout_navigation::LayoutMenuData::from_shell(shell),
            crop: shell.crop_preview(),
            needs_crop_confirmation: shell.crop_needs_confirmation(),
            held_crop_reload: shell.crop_reload_pending_confirmation(),
            utility_menu: match shell.contextual {
                Some(crate::page_browser::ContextualSurface::PresenterMenu { tools }) => {
                    Some(tools)
                }
                _ => None,
            },
            number_focus: shell.number_input_focus.clone(),
            font_search_focus: shell.font_search_focus.clone(),
            displays: shell.display_panel(),
            error_dismissible: shell.graphics_error.is_some() || shell.error.is_some(),
            error: shell
                .graphics_error
                .as_ref()
                .map(|error| shell.locale.error("wb-upload-error", error))
                .or_else(|| shell.error.clone())
                .or_else(|| shell.monitor_error_text()),
            shell_warnings: shell
                .warnings
                .iter()
                .chain(&shell.shortcut_warnings)
                .cloned()
                .collect(),
            document_warnings: {
                let generation = shell.state.generation();
                let dismissed = shell.dismissed_warning_generation == generation;
                layout_navigation::document_warnings(shell)
                    .into_iter()
                    .filter(|(key, _)| {
                        !(dismissed && shell.dismissed_document_warnings.contains(key))
                    })
                    .collect()
            },
            start_reason: shell.start_reason(),
            start_needs_displays: shell.start_blocked_by_missing_audience(),
            projection: shell.projection_status(),
            configured_target: shell.configured_projection_target(),
            home_preview: shell.home_preview.clone(),
            return_attempt: shell.return_attempt_token(),
            start_mode: shell.settings.settings.display.start_mode,
            start_menu: matches!(
                shell.contextual,
                Some(crate::page_browser::ContextualSurface::StartMode)
            ),
            loading: shell.loading,
            busy: shell.busy(),
            can_open: shell.import_allowed() && !shell.busy(),
            dirty: shell.settings.dirty,
            save_error: shell.settings.save_error.as_ref().map(ToString::to_string),
            workbench: workbench_view::WorkbenchData::from_shell(shell),
            preferences: settings_view::SettingsData::from_shell(shell),
            recent: shell
                .settings
                .settings
                .general
                .recent_files
                .iter()
                .take(3)
                .map(|path| RecentFile {
                    path: path.clone(),
                    last_opened: home_view::last_opened(
                        shell.locale,
                        shell
                            .settings
                            .settings
                            .general
                            .recent_opened_at
                            .get(path)
                            .copied(),
                        jiff::tz::TimeZone::system(),
                    ),
                })
                .collect(),
        }
    }
}

pub(crate) struct Presenter {
    material: material::Material,
    shell: WeakEntity<Shell>,
    data: PresenterData,
    locale: crate::locale::Locale,
    focus: FocusHandle,
    modal_focus: FocusHandle,
    contextual_focus: FocusHandle,
    utility_focus: [FocusHandle; 4],
    utility_trigger_focus: [FocusHandle; 2],
    utility_anchor: [std::rc::Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>; 2],
    number_focus: FocusHandle,
    number_layout: number_input::NumberLayout,
    number_selecting: std::rc::Rc<std::cell::Cell<bool>>,
    contextual_anchor: std::rc::Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>,
    layout_anchor: std::rc::Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>,
    start_anchor: std::rc::Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>,
    start_row_focus: [FocusHandle; 3],
    layout_trigger_focus: FocusHandle,
    layout_row_focus: [FocusHandle; layout_navigation::ROW_COUNT],
    warning_dismiss_focus: Vec<FocusHandle>,
    layout_scroll: gpui::ScrollHandle,
    layout_row_reveals: [ScrollReveal; layout_navigation::ROW_COUNT],
    had_layout_menu: bool,
    had_crop_id: Option<u64>,
    crop_layout_focus: [FocusHandle; 5],
    crop_cancel_focus: FocusHandle,
    had_browser: Option<u64>,
    browser_scroll: gpui::ScrollHandle,
    had_browser_tile: Option<usize>,
    browser_tile_focus: [FocusHandle; 16],
    browser_tile_reveals: [ScrollReveal; 16],
    browser_outline_focus: Vec<FocusHandle>,
    browser_outline_reveals: Vec<ScrollReveal>,
    browser_outline_scroll: gpui::ScrollHandle,
    aux_outline_focus: Vec<FocusHandle>,
    aux_outline_reveals: Vec<ScrollReveal>,
    aux_outline_scroll: gpui::ScrollHandle,
    had_aux_generation: Option<ferrostage_core::DocumentGeneration>,
    had_aux_current_outline: Option<usize>,
    had_aux_outline_focus: Option<usize>,
    pointer_focus_active: bool,
    had_browser_view: Option<crate::workbench::BrowserView>,
    had_outline_focus: Option<usize>,
    progress_focus: FocusHandle,
    displays_shortcut_focus: FocusHandle,
    font_picker_focus: FocusHandle,
    font_search: Option<gpui::Entity<font_search::FontSearch>>,
    font_results_scroll: gpui::ScrollHandle,
    last_font_candidate: Option<(String, usize)>,
    settings_scroll: gpui::ScrollHandle,
    font_trigger_anchor: gpui::ScrollAnchor,
    home_focus: [FocusHandle; 9],
    home_scroll: gpui::ScrollHandle,
    home_reveals: [ScrollReveal; 9],
    home_textures: std::rc::Rc<std::cell::RefCell<crate::texture_cache::TextureCache<u64>>>,
    return_focus: Option<FocusHandle>,
    had_modal: bool,
    textures: std::rc::Rc<
        std::cell::RefCell<crate::texture_cache::TextureCache<crate::workbench::Surface>>,
    >,
    split_drag: Option<(crate::workbench::WorkbenchLayout, SplitAxis)>,
    settings_drag: std::rc::Rc<std::cell::Cell<Option<&'static str>>>,
    drawing: std::rc::Rc<std::cell::Cell<bool>>,
    paint_ms: std::rc::Rc<std::cell::Cell<f64>>,
    traced_preview: std::rc::Rc<std::cell::Cell<Option<ferrostage_core::DocumentGeneration>>>,
    #[cfg(all(test, feature = "test-support"))]
    rendered_titlebar: std::cell::RefCell<Option<titlebar::TitlebarProbe>>,
}

/// Which workbench divider is being dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SplitAxis {
    /// Divider between the two columns; dragging moves it horizontally.
    Column,
    /// Divider between the two panes of one column; dragging moves it vertically.
    Row,
}

/// Page-browser thumbnails keep a black letterbox; presenter panes show the
/// workbench canvas.
pub(crate) fn letterbox(surface: crate::workbench::Surface) -> Option<u32> {
    matches!(surface, crate::workbench::Surface::Thumbnail(_)).then_some(0x000000)
}

/// Semantic dot colour of the header stage badge; the label always accompanies it.
pub(crate) fn stage_dot(stage: SessionStage, p: Palette) -> u32 {
    match stage {
        SessionStage::Idle => p.muted,
        SessionStage::Ready => p.ink,
        SessionStage::Presenting => p.focus,
    }
}

/// Loaded-document header utilities use the quiet text face.
pub(crate) fn quiet_header(stage: SessionStage, intent: &Intent) -> bool {
    stage != SessionStage::Idle
        && matches!(
            intent,
            Intent::Home
                | Intent::Open
                | Intent::Settings
                | Intent::Displays
                | Intent::PresenterMenu(false)
                | Intent::Core(
                    ferrostage_core::PresentationCommand::PauseTimer
                        | ferrostage_core::PresentationCommand::ResumeTimer
                        | ferrostage_core::PresentationCommand::ResetTimer
                )
        )
}

/// Maps presenter button intents to semantic kinds. Controls placed inside a
/// `segmented(p)` track resolve to segmented kinds (`Segment` / `Black` /
/// `White` / `Tool`) so unselected options rest at `Tint::TRANSPARENT` instead
/// of double-darkening over the translucent `control` track.
pub(crate) fn button_kind(intent: &Intent, primary: bool, menu_row: bool) -> theme::ButtonKind {
    let segment = matches!(
        intent,
        Intent::EditSetting(_, _)
            | Intent::BeginSettingEdit(_)
            | Intent::ToggleFontPicker
            | Intent::CropLayout { .. }
            | Intent::GridDensity { .. }
            | Intent::BrowserMode { .. }
            | Intent::BrowserView { .. }
            | Intent::PresenterMenu(true)
            | Intent::ReturnPosition
            | Intent::ClearReturnPosition
    );
    match intent {
        _ if segment => theme::ButtonKind::Segment,
        // A menu entry has no track to lift from; selection uses the row wash.
        Intent::Tool(_) if menu_row => theme::ButtonKind::Utility,
        Intent::Start | Intent::Resume => theme::ButtonKind::Primary,
        Intent::Stop => theme::ButtonKind::Stop,
        Intent::Core(ferrostage_core::PresentationCommand::ClearStrokes) => {
            theme::ButtonKind::Destructive
        }
        Intent::Next
        | Intent::Previous
        | Intent::StartModeMenu
        | Intent::Document
        | Intent::ToggleAutoplay => theme::ButtonKind::Navigation,
        Intent::Black => theme::ButtonKind::Black,
        Intent::White => theme::ButtonKind::White,
        Intent::Tool(_) => theme::ButtonKind::Tool,
        _ if primary => theme::ButtonKind::Primary,
        _ => theme::ButtonKind::Utility,
    }
}

struct FilenameTooltip {
    filename: String,
    palette: Palette,
    typography: theme::Typography,
}

impl Render for FilenameTooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        material::floating_surface(self.palette)
            .id("presenter-text-tooltip")
            .debug_selector(|| "presenter-text-tooltip".into())
            .max_w(px(560.))
            .p(px(12.))
            .text_color(rgb(self.palette.ink))
            .font(self.typography.font())
            .text_size(px(self.typography.size(14.)))
            .whitespace_normal()
            .child(self.filename.clone())
    }
}

pub(super) struct ButtonOptions {
    pub enabled: bool,
    pub primary: bool,
    pub min_h: f32,
    pub compact: bool,
}

impl Presenter {
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn presented_error(&self) -> Option<&str> {
        self.data.error.as_deref()
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn document_warnings_probe(&self) -> Vec<(&str, &str)> {
        self.data
            .document_warnings
            .iter()
            .map(|(key, text)| (key.as_str(), text.as_str()))
            .collect()
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn recent_probe(&self) -> Vec<(&str, &str)> {
        self.data
            .recent
            .iter()
            .map(|recent| (recent.path.as_str(), recent.last_opened.as_str()))
            .collect()
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn seed_browser_failure(&mut self, index: usize, cx: &mut Context<Self>) {
        self.data.browser.as_mut().unwrap().failed_thumbnails = vec![index];
        cx.notify();
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn browser_focused_tile(&self, window: &Window) -> Option<usize> {
        self.browser_tile_focus
            .iter()
            .position(|focus| focus.is_focused(window))
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn browser_focused_outline(&self, window: &Window) -> Option<usize> {
        self.browser_outline_focus
            .iter()
            .position(|focus| focus.is_focused(window))
            .and_then(|index| {
                self.data
                    .browser
                    .as_ref()?
                    .outline
                    .get(index)
                    .map(|entry| entry.id)
            })
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn focus_aux_outline_row(
        &self,
        index: usize,
        window: &mut Window,
        cx: &mut gpui::App,
    ) {
        window.focus(&self.aux_outline_focus[index], cx);
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn font_picker_focused(&self, window: &Window) -> bool {
        self.font_picker_focus.is_focused(window)
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn typography_probe(&self) -> (String, f32, bool) {
        (
            self.data.typography.family.clone(),
            self.data.typography.size(14.),
            self.data.typography.missing,
        )
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn font_search_probe(
        &self,
        cx: &gpui::App,
    ) -> Option<(crate::locale::Locale, Option<(&'static str, &'static str)>)> {
        self.font_search
            .as_ref()
            .map(|search| search.read(cx).locale_probe())
    }
    pub(crate) fn ui_text_size(&self, role: f32) -> f32 {
        self.data.typography.size(role)
    }
    pub(crate) fn well_bg(&self, p: Palette) -> gpui::Rgba {
        self.material.well_bg(p)
    }
    pub(crate) fn control_bg(&self, p: Palette) -> gpui::Rgba {
        self.material.control_bg(p)
    }
    pub(crate) fn control_edge_color(&self, p: Palette) -> gpui::Rgba {
        self.material.control_edge_color(p)
    }
    pub(crate) fn hairline_color(&self, p: Palette) -> gpui::Rgba {
        self.material.hairline_color(p)
    }
    pub(crate) fn staged(&self, attempt: u64) -> bool {
        self.textures.borrow().staged(attempt)
    }
    pub(crate) fn promote(&mut self, attempt: u64, cx: &mut gpui::App) -> bool {
        self.textures.borrow_mut().promote(attempt, cx)
    }
    pub(crate) fn cancel_staging(&mut self, cx: &mut gpui::App) {
        self.textures.borrow_mut().cancel_stage(cx);
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn seed_budget_image(
        &mut self,
        frame: ferrostage_core::BgraFrame,
        budget: usize,
        window: &mut Window,
        cx: &mut gpui::App,
    ) {
        let mut cache = self.textures.borrow_mut();
        cache.sync(
            &[(crate::workbench::Surface::Current, frame)],
            &[crate::workbench::Surface::Current],
            budget,
            window,
            cx,
        );
        assert!(cache.paint(
            crate::workbench::Surface::Current,
            None,
            window,
            cx,
            |_, _, _, _| Ok(())
        ));
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn current_texture_probe(
        &self,
    ) -> (Option<ferrostage_core::BgraFrame>, Option<String>) {
        let cache = self.textures.borrow();
        (
            cache.frame(crate::workbench::Surface::Current),
            cache.error(),
        )
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn fail_current_upload(
        &mut self,
        frame: ferrostage_core::BgraFrame,
        window: &mut Window,
        cx: &mut gpui::App,
    ) {
        let mut cache = self.textures.borrow_mut();
        let budget = cache.effective_budget();
        cache.sync(
            &[(crate::workbench::Surface::Current, frame)],
            &[crate::workbench::Surface::Current],
            budget,
            window,
            cx,
        );
        assert!(!cache.paint(
            crate::workbench::Surface::Current,
            None,
            window,
            cx,
            |_, _, _, _| Err("injected one-shot current upload failure".into())
        ));
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn warning_dismiss_focus(&self, index: usize) -> FocusHandle {
        self.warning_dismiss_focus[index].clone()
    }
    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn effective_texture_budget(&self) -> usize {
        self.textures.borrow().effective_budget()
    }
    pub(crate) fn accepts_texture_budget(&self, bytes: usize) -> bool {
        self.textures.borrow().accepts_budget(bytes)
    }
    pub(crate) fn apply_texture_budget(&mut self, bytes: usize) -> Result<(), String> {
        self.textures.borrow_mut().apply_budget(bytes)
    }
    pub fn new(
        shell: WeakEntity<Shell>,
        locale: crate::locale::Locale,
        data: PresenterData,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        if let Some(model) = shell.upgrade() {
            cx.observe(&model, |presenter, model, cx| {
                // GPUI delivers entity notifications after the controller lease
                // ends. Keep reads here, outside all synchronous draw paths.
                let data = PresenterData::from_shell(model.read(cx));
                if data.return_attempt.as_ref().is_some_and(|attempt| {
                    presenter
                        .data
                        .return_attempt
                        .as_ref()
                        .is_none_or(|old| !std::rc::Rc::ptr_eq(old, attempt))
                }) {
                    presenter
                        .textures
                        .borrow_mut()
                        .retry_failed(crate::workbench::Surface::Current);
                }
                presenter.locale = data.locale;
                presenter.data = data;
                cx.notify();
            })
            .detach();
        }
        cx.observe_window_activation(window, |presenter, _, cx| {
            presenter.pointer_focus_active = false;
            cx.notify();
        })
        .detach();
        cx.on_release(|presenter, cx| {
            presenter.textures.borrow_mut().release(cx);
            presenter.home_textures.borrow_mut().release(cx);
        })
        .detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let home_scroll = gpui::ScrollHandle::new();
        let home_reveals = std::array::from_fn(|_| ScrollReveal::for_handle(home_scroll.clone()));
        let home_focus = std::array::from_fn(|_| cx.focus_handle());
        let browser_scroll = gpui::ScrollHandle::new();
        let browser_tile_reveals =
            std::array::from_fn(|_| ScrollReveal::for_handle(browser_scroll.clone()));
        let browser_tile_focus = std::array::from_fn(|_| cx.focus_handle());
        let layout_scroll = gpui::ScrollHandle::new();
        let layout_row_reveals =
            std::array::from_fn(|_| ScrollReveal::for_handle(layout_scroll.clone()));
        let layout_row_focus = std::array::from_fn(|_| cx.focus_handle());
        for (index, handle) in layout_row_focus.iter().enumerate() {
            cx.on_focus(handle, window, move |this, window, cx| {
                if !this.pointer_focus_active {
                    this.layout_row_reveals[index].scroll_into_view(window, cx);
                }
                cx.notify();
            })
            .detach();
        }
        for (index, handle) in home_focus.iter().enumerate() {
            cx.on_focus(handle, window, move |this, window, cx| {
                if !this.pointer_focus_active {
                    this.home_reveals[index].scroll_into_view(window, cx);
                }
                cx.notify();
            })
            .detach();
            cx.on_focus_out(handle, window, |_, _, _, cx| cx.notify())
                .detach();
        }
        let progress_focus = cx.focus_handle();
        cx.on_focus(&progress_focus, window, |_, _, cx| cx.notify())
            .detach();
        cx.on_focus_out(&progress_focus, window, |_, _, _, cx| cx.notify())
            .detach();
        let number_focus = data.number_focus.clone();
        let settings_scroll = gpui::ScrollHandle::new();
        Self {
            shell,
            data,
            locale,
            material: material::Material::default(),
            focus,
            modal_focus: cx.focus_handle(),
            contextual_focus: cx.focus_handle(),
            utility_focus: std::array::from_fn(|_| cx.focus_handle()),
            utility_trigger_focus: std::array::from_fn(|_| cx.focus_handle()),
            utility_anchor: Default::default(),
            number_focus,
            number_layout: Default::default(),
            number_selecting: Default::default(),
            contextual_anchor: Default::default(),
            layout_anchor: Default::default(),
            start_anchor: Default::default(),
            start_row_focus: std::array::from_fn(|_| cx.focus_handle()),
            layout_trigger_focus: cx.focus_handle(),
            layout_row_focus,
            warning_dismiss_focus: Vec::new(),
            layout_scroll,
            layout_row_reveals,
            had_layout_menu: false,
            had_crop_id: None,
            crop_layout_focus: std::array::from_fn(|_| cx.focus_handle()),
            crop_cancel_focus: cx.focus_handle(),
            had_browser: None,
            browser_scroll,
            had_browser_tile: None,
            browser_tile_focus,
            browser_tile_reveals,
            browser_outline_focus: Vec::new(),
            browser_outline_reveals: Vec::new(),
            browser_outline_scroll: gpui::ScrollHandle::new(),
            aux_outline_focus: Vec::new(),
            aux_outline_reveals: Vec::new(),
            aux_outline_scroll: gpui::ScrollHandle::new(),
            had_aux_generation: None,
            had_aux_current_outline: None,
            had_aux_outline_focus: None,
            pointer_focus_active: false,
            had_browser_view: None,
            had_outline_focus: None,
            progress_focus,
            displays_shortcut_focus: cx.focus_handle(),
            font_picker_focus: cx.focus_handle(),
            font_search: None,
            font_results_scroll: gpui::ScrollHandle::new(),
            last_font_candidate: None,
            font_trigger_anchor: gpui::ScrollAnchor::for_handle(settings_scroll.clone()),
            settings_scroll,
            home_focus,
            home_scroll,
            home_textures: Default::default(),
            home_reveals,
            return_focus: None,
            had_modal: false,
            textures: Default::default(),
            split_drag: None,
            settings_drag: Default::default(),
            drawing: Default::default(),
            paint_ms: Default::default(),
            traced_preview: Default::default(),
            #[cfg(all(test, feature = "test-support"))]
            rendered_titlebar: std::cell::RefCell::new(None),
        }
    }

    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn rendered_document(&self) -> (&str, usize, usize) {
        (
            &self.data.filename,
            self.data.workbench.overlay.current_page.0 + 1,
            self.data.pages,
        )
    }

    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn titlebar_probe(&self) -> Option<titlebar::TitlebarProbe> {
        self.rendered_titlebar.borrow().clone()
    }

    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn displays_shortcut_focused(&self, window: &Window) -> bool {
        self.displays_shortcut_focus.is_focused(window)
    }

    #[cfg(all(test, feature = "test-support"))]
    pub(crate) fn material_probe(&self) -> material::MaterialProbe {
        self.material.probe()
    }

    pub(crate) fn button(
        &self,
        id: String,
        label: String,
        enabled: bool,
        primary: bool,
        intent: Intent,
        palette: Palette,
    ) -> Stateful<Div> {
        self.button_with_options(
            id,
            label,
            ButtonOptions {
                enabled,
                primary,
                min_h: theme::CONTROL,
                compact: false,
            },
            intent,
            palette,
        )
    }

    pub(super) fn button_with_options(
        &self,
        id: String,
        label: String,
        options: ButtonOptions,
        intent: Intent,
        palette: Palette,
    ) -> Stateful<Div> {
        let ButtonOptions {
            enabled,
            primary,
            min_h,
            compact,
        } = options;
        let session = matches!(&intent, Intent::Start | Intent::Stop);
        let stop = matches!(&intent, Intent::Stop);
        let blank = match &intent {
            Intent::Black => Some(0x000000),
            Intent::White => Some(0xFFFFFF),
            _ => None,
        };
        let quiet_header = quiet_header(self.data.stage, &intent);
        // Menu triggers draw their open/closed chevron after the label.
        let chevron = match &intent {
            Intent::StartModeMenu => Some(self.data.start_menu),
            Intent::Document => Some(self.data.layout_menu.is_some()),
            Intent::PresenterMenu(true) => Some(self.data.utility_menu == Some(true)),
            _ => None,
        };
        let preference_control = matches!(
            &intent,
            Intent::EditSetting(_, _)
                | Intent::CropLayout { .. }
                | Intent::BeginSettingEdit(_)
                | Intent::ToggleFontPicker
                | Intent::GridDensity { .. }
                | Intent::BrowserMode { .. }
                | Intent::BrowserView { .. }
        );
        let menu_row = self.utility_row_index(&id).is_some();
        let kind = button_kind(&intent, primary, menu_row);
        let is_segmented = matches!(
            kind,
            theme::ButtonKind::Segment
                | theme::ButtonKind::Black
                | theme::ButtonKind::White
                | theme::ButtonKind::Tool
        );
        let selected = match &intent {
            Intent::ToggleAutoplay => self.data.workbench.autoplay_paused,
            Intent::CropLayout { .. } => primary,
            Intent::Black => {
                self.data.workbench.overlay.blank_mode == Some(ferrostage_core::BlankMode::Black)
            }
            Intent::White => {
                self.data.workbench.overlay.blank_mode == Some(ferrostage_core::BlankMode::White)
            }
            Intent::Tool(_) | Intent::PresenterMenu(true) => primary,
            _ if preference_control => primary,
            _ => false,
        };
        // Choices whose selection can change reserve a fixed indicator slot, so
        // selecting never changes the width. Steppers and restore actions do not.
        let indicator_slot = blank.is_none()
            && match &intent {
                Intent::EditSetting(_, _) => {
                    !(id.ends_with("-minus") || id.ends_with("-plus") || id.ends_with("-default"))
                }
                Intent::ToggleAutoplay
                | Intent::Tool(_)
                | Intent::PresenterMenu(true)
                | Intent::CropLayout { .. }
                | Intent::GridDensity { .. }
                | Intent::BrowserMode { .. }
                | Intent::BrowserView { .. }
                | Intent::ToggleFontPicker => true,
                _ => false,
            };
        let toggle =
            (indicator_slot && !matches!(&intent, Intent::PresenterMenu(_))) || blank.is_some();
        // Header, timer and menu-row actions rest on their surface without a fill.
        let quiet_face = quiet_header || menu_row;
        let quiet = quiet_face && !selected;
        let style = palette.button(kind, enabled, selected, self.material.is_glass());
        let text_ink = if matches!(&intent, Intent::ReturnPosition) && enabled {
            palette.accent_text
        } else {
            style.ink
        };
        let indicator = style.indicator.filter(|_| selected);
        let selected_id = id.clone();
        let face_id = format!("{id}-face");
        let face_selector = face_id.clone();
        let face_border = if selected {
            self.material.hairline_color(palette)
        } else {
            theme::Tint::TRANSPARENT.color()
        };
        let horizontal_pad = if quiet_face || (compact && !session) {
            theme::SPACE_SM
        } else if session && !stop {
            if compact {
                theme::SPACE_MD
            } else {
                theme::SPACE_LG
            }
        } else if session
            || matches!(
                kind,
                theme::ButtonKind::Navigation
                    | theme::ButtonKind::Segment
                    | theme::ButtonKind::Black
                    | theme::ButtonKind::White
                    | theme::ButtonKind::Tool
            )
        {
            theme::SPACE_MD
        } else {
            theme::SPACE_LG
        };
        let inner_gap = if compact {
            theme::SPACE_XS
        } else {
            theme::SPACE_SM
        };
        self.activation_target(id.clone(), label.clone(), enabled, intent, palette)
            .when(toggle, |view| {
                view.aria_toggled(if selected {
                    gpui::Toggled::True
                } else {
                    gpui::Toggled::False
                })
            })
            .rounded(px(style.radius + theme::FOCUS_GAP))
            .child(
                div()
                    .id(SharedString::from(face_id))
                    .debug_selector(move || face_selector.clone())
                    .min_h(px(min_h))
                    .px(px(horizontal_pad))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(inner_gap))
                    .relative()
                    .rounded(px(style.radius))
                    .when(is_segmented, |view| {
                        view.border_1().border_color(face_border)
                    })
                    .when(!quiet && style.fill.alpha > 0.0, |view| {
                        view.bg(style.fill.color())
                    })
                    .text_color(rgb(text_ink))
                    .when(
                        matches!(kind, theme::ButtonKind::Primary | theme::ButtonKind::Stop),
                        |view| view.font_weight(gpui::FontWeight::SEMIBOLD),
                    )
                    .min_w_0()
                    .when(
                        session && self.data.stage != SessionStage::Presenting,
                        |view| {
                            let start_w = if compact {
                                theme::START_WIDTH - theme::SPACE_SM
                            } else {
                                theme::START_WIDTH
                            };
                            view.min_w(px(self.data.typography.size(start_w)))
                        },
                    )
                    .text_size(px(self.data.typography.size(14.)))
                    .when(session, |view| {
                        view.child(Self::session_icon(stop, style.ink))
                    })
                    .when(indicator_slot, |view| {
                        view.child(div().size(px(8.)).flex_shrink_0().rounded_full().when_some(
                            indicator,
                            |dot, color| {
                                dot.debug_selector(move || format!("{selected_id}-selected"))
                                    .bg(rgb(color))
                            },
                        ))
                    })
                    .when_some(blank, |view, color| {
                        // Fixed 20px ring slot preserves zero width shift while keeping
                        // both black and white 4px-radius swatches framed by control_edge.
                        let selected_id = id.clone();
                        let swatch_id = id.clone();
                        view.child(
                            div()
                                .size(px(20.))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(theme::CHECK_RADIUS + 2.))
                                .border_2()
                                .border_color(if selected {
                                    rgb(palette.focus).into()
                                } else {
                                    gpui::transparent_black()
                                })
                                .when(selected, |ring| {
                                    ring.debug_selector(move || format!("{selected_id}-selected"))
                                })
                                .child(
                                    div()
                                        .debug_selector(move || format!("{swatch_id}-swatch"))
                                        .size(px(14.))
                                        .flex_shrink_0()
                                        .rounded(px(theme::CHECK_RADIUS))
                                        .bg(rgb(color))
                                        .border_1()
                                        .border_color(self.material.control_edge_color(palette)),
                                ),
                        )
                    })
                    .child(div().when(!session, |view| view.truncate()).child(label))
                    .when_some(chevron, |view, open| {
                        view.child(Self::chevron(
                            open,
                            style.ink,
                            format!("{id}-chevron-{}", if open { "open" } else { "closed" }),
                        ))
                    })
                    .when(enabled, |view| {
                        view.hover(move |state| state.bg(style.hover.color()))
                            .active(move |state| state.bg(style.pressed.color()).top(px(1.)))
                    }),
            )
    }

    /// Shared event/focus boundary; each caller retains its own visual face.
    fn activation_target(
        &self,
        id: String,
        label: String,
        enabled: bool,
        intent: Intent,
        palette: Palette,
    ) -> Stateful<Div> {
        self.activation_target_with_double_click(id, label, enabled, intent, None, palette)
    }

    fn activation_target_with_double_click(
        &self,
        id: String,
        label: String,
        enabled: bool,
        intent: Intent,
        double_click: Option<Intent>,
        palette: Palette,
    ) -> Stateful<Div> {
        let target = self.shell.clone();
        let keyboard = target.clone();
        let a11y = target.clone();
        let click = intent.clone();
        let accessible = intent.clone();
        let page_control = id.starts_with("page-")
            || id.starts_with("outline-")
            || id.starts_with("thumbnail-")
            || matches!(
                id.as_str(),
                "grid-prev" | "grid-next" | "commit-jump" | "close-browser"
            );
        let anchor = if id == "document-options" {
            self.layout_anchor.clone()
        } else if id == "start-mode" {
            self.start_anchor.clone()
        } else if id == "more" || id == "drawing-tools" {
            self.utility_anchor[usize::from(id == "drawing-tools")].clone()
        } else {
            self.contextual_anchor.clone()
        };
        let measure_anchor = matches!(
            id.as_str(),
            "workbench-progress" | "document-options" | "start-mode" | "more" | "drawing-tools"
        );
        let home_index = (self.data.stage == SessionStage::Idle)
            .then(|| {
                [
                    "settings",
                    "displays",
                    "welcome-open",
                    "recent-0",
                    "recent-1",
                    "recent-2",
                    "retry-save",
                    "home-open-selected",
                    "home-preview-retry",
                ]
                .iter()
                .position(|candidate| *candidate == id)
            })
            .flatten();
        div()
            .id(SharedString::from(id.clone()))
            .relative()
            .debug_selector(|| id.clone())
            .role(Role::Button)
            .key_context("FerroStageButton")
            .max_w_full()
            .min_w_0()
            .accessibility_id(SharedString::from(id.clone()))
            .aria_label(if enabled {
                label.clone()
            } else {
                self.locale
                    .format("disabled-label", &[("label", label.clone())])
            })
            .tab_index(0)
            .tab_stop(
                enabled
                    && (self.data.utility_menu.is_none()
                        || matches!(
                            id.as_str(),
                            "home"
                                | "open"
                                | "settings"
                                | "pen"
                                | "highlighter"
                                | "eraser"
                                | "clear-strokes"
                        ))
                    && (self.data.browser.is_none() || page_control)
                    && (self.data.layout_menu.is_none()
                        || id.starts_with("layout-row-")
                        || id == "crop-check"),
            )
            .when(id == "more" || id == "drawing-tools", |view| {
                view.track_focus(
                    &self.utility_trigger_focus[usize::from(id == "drawing-tools")]
                        .clone()
                        .tab_stop(self.data.utility_menu.is_none()),
                )
                .aria_expanded(self.data.utility_menu == Some(id == "drawing-tools"))
            })
            .when_some(self.utility_row_index(&id), |view, index| {
                view.track_focus(&self.utility_focus[index])
            })
            .border(px(theme::FOCUS_WIDTH))
            // Transparent at rest so menus and segmented groups keep their own surface.
            .border_color(gpui::transparent_black())
            .rounded(px(theme::RADIUS + theme::FOCUS_GAP))
            .p(px(theme::FOCUS_GAP))
            .focus(|style| style.border_color(rgb(palette.focus)))
            .when(id == "document-options", |view| {
                view.aria_expanded(self.data.layout_menu.is_some())
                    .track_focus(&self.layout_trigger_focus.clone().tab_stop(
                        enabled && self.data.browser.is_none() && self.data.layout_menu.is_none(),
                    ))
            })
            .when_some(home_index, |view, index| {
                view.track_focus(&self.home_focus[index].clone().tab_stop(enabled))
                    .child(self.home_reveals[index].measure())
            })
            .when(measure_anchor, |view| {
                view.child(
                    gpui::canvas(
                        |_, _, _| (),
                        move |bounds, _, _, _| {
                            anchor.set(bounds.dilate(px(theme::FOCUS_WIDTH + theme::FOCUS_GAP)))
                        },
                    )
                    .absolute()
                    .size_full(),
                )
            })
            .on_click(move |event, _, cx| {
                if enabled {
                    let dispatched = match (event, &double_click) {
                        (gpui::ClickEvent::Mouse(mouse), Some(open_intent))
                            if mouse.down.button == gpui::MouseButton::Left
                                && mouse.up.button == gpui::MouseButton::Left
                                && mouse.down.click_count >= 2 =>
                        {
                            open_intent.clone()
                        }
                        _ => click.clone(),
                    };
                    actions::dispatch(&target, dispatched, cx);
                }
            })
            .on_action(move |_: &actions::ActivateButton, _, cx| {
                cx.stop_propagation();
                if enabled {
                    actions::dispatch(&keyboard, intent.clone(), cx);
                }
            })
            .when(enabled, |view| {
                view.on_a11y_action(AccessibleAction::Click, move |_, _, cx| {
                    actions::dispatch(&a11y, accessible.clone(), cx)
                })
            })
    }

    /// Full-height panel that holds a modal page (settings, displays, crop check).
    /// Keeps `overflow_hidden` on an inner wrapper so the panel's outer drop shadow is never clipped.
    fn modal_surface(&self, p: Palette, content: impl IntoElement) -> Div {
        self.material
            .panel(p)
            .size_full()
            .min_h_0()
            .min_w_0()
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
    }

    /// One `control` track holding the options of a segmented control. Uses the
    /// desktop container radius (`PANEL_RADIUS = 8px`) matching each child's outer
    /// focus ring (`CONTROL_RADIUS + FOCUS_GAP = 8px`) with 6px inner segments.
    fn segmented(&self, p: Palette) -> Div {
        div()
            .flex()
            .items_center()
            .flex_wrap()
            .rounded(px(theme::PANEL_RADIUS))
            .bg(self.material.control_bg(p))
            .border_1()
            .border_color(self.material.hairline_color(p))
    }

    /// Shared L2 text tooltip builder for truncated filenames, paths and progress details.
    pub(super) fn text_tooltip(
        &self,
        text: String,
        palette: Palette,
    ) -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView + 'static {
        let typography = self.data.typography.clone();
        move |_, cx| {
            cx.new(|_| FilenameTooltip {
                filename: text.clone(),
                palette,
                typography: typography.clone(),
            })
            .into()
        }
    }

    fn command_bar(&self, p: Palette, window: &Window) -> gpui::AnyElement {
        let l = self.locale;
        let stage = self.data.stage;
        let busy = self.data.busy;
        let stage_label = match stage {
            SessionStage::Idle => l.text("stage-idle"),
            SessionStage::Ready => l.text("stage-ready"),
            SessionStage::Presenting => l.text("stage-presenting"),
        };
        let filename = self.data.filename.clone();
        let narrow = window.viewport_size().width < px(800.);
        let control = px(theme::CONTROL + (theme::FOCUS_WIDTH + theme::FOCUS_GAP) * 2.);
        let identity = div()
            .flex()
            .items_center()
            .gap(px(theme::SPACE_MD))
            // Keep the clock, stage and a visible filename target together when rows wrap.
            .min_w(px(if narrow { 0. } else { self.ui_text_size(220.) }))
            .flex_1()
            .when_some(self.clock_readout(p), |view, clock| view.child(clock))
            .child(
                div()
                    .id("document-title")
                    .debug_selector(|| "document-title".into())
                    .accessibility_id("document-title")
                    .role(Role::Label)
                    .aria_value(filename.clone())
                    .tooltip(self.text_tooltip(filename.clone(), p))
                    .min_h(control)
                    .min_w(px(self.ui_text_size(24.)))
                    .flex()
                    .items_center()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_size(px(self.data.typography.size(16.)))
                    .text_color(rgb(p.ink))
                    .truncate()
                    .child(filename.clone()),
            )
            .child(
                div()
                    .id("stage-label")
                    .debug_selector(|| "stage-label".into())
                    .flex_shrink_0()
                    .min_h(px(theme::SPACE_XL))
                    .px(px(theme::SPACE_SM))
                    .flex()
                    .items_center()
                    .gap(px(theme::SPACE_XS))
                    .rounded_full()
                    .bg(if stage == SessionStage::Presenting {
                        rgb(p.accent_wash)
                    } else {
                        self.material.control_bg(p)
                    })
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_size(px(self.data.typography.size(12.)))
                    .text_color(rgb(p.body))
                    .child(
                        div()
                            .id("stage-dot")
                            .debug_selector(|| "stage-dot".into())
                            .size(px(theme::SPACE_SM))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(rgb(stage_dot(stage, p))),
                    )
                    .child(stage_label),
            );
        let timer = div()
            .flex_shrink_0()
            .max_w_full()
            .min_h(control)
            .flex()
            .items_center()
            .child(self.timer_panel(p, window));
        // Equal flexible sides keep the timer centered on the window until one
        // side's content no longer fits; actions never shrink below content.
        let mut utility_group = div()
            .id("presenter-utility-group")
            .debug_selector(|| "presenter-utility-group".into())
            .flex()
            .items_center()
            .when(narrow, |view| view.flex_wrap())
            .rounded(px(theme::PANEL_RADIUS))
            .bg(self.material.control_bg(p))
            .border_1()
            .border_color(self.material.hairline_color(p));
        if stage == SessionStage::Presenting {
            utility_group = utility_group.child(self.button(
                "more".into(),
                l.text("more").into(),
                !busy,
                false,
                Intent::PresenterMenu(false),
                p,
            ));
        } else if stage != SessionStage::Idle {
            utility_group = utility_group.child(self.button(
                "home".into(),
                l.text("home").into(),
                !busy,
                false,
                Intent::Home,
                p,
            ));
        }
        utility_group = utility_group
            .when(stage != SessionStage::Presenting, |view| {
                view.child(self.button(
                    "open".into(),
                    l.text("open").into(),
                    self.data.can_open,
                    false,
                    Intent::Open,
                    p,
                ))
                .child(self.button(
                    "settings".into(),
                    l.text("settings").into(),
                    !busy,
                    false,
                    Intent::Settings,
                    p,
                ))
            })
            .child(self.button(
                "displays".into(),
                l.text("displays").into(),
                !busy,
                false,
                Intent::Displays,
                p,
            ));
        let actions = div()
            .id("presenter-actions")
            .debug_selector(|| "presenter-actions".into())
            .flex()
            .items_center()
            .justify_end()
            .gap(px(theme::SPACE_SM))
            .when(narrow, |view| view.w_full().flex_wrap())
            .when(!narrow, |view| view.flex_1())
            // Layout & navigation needs a mapped document session.
            .when(!self.data.workbench.steps.is_empty(), |view| {
                view.child(self.button(
                    "document-options".into(),
                    l.text("wb-document").into(),
                    !busy,
                    false,
                    Intent::Document,
                    p,
                ))
                .child(
                    div()
                        .id("presenter-actions-divider")
                        .debug_selector(|| "presenter-actions-divider".into())
                        .w(px(1.))
                        .h(px(theme::SPACE_XL))
                        .flex_shrink_0()
                        .bg(self.material.hairline_color(p)),
                )
            })
            .child(utility_group);
        let mut bar = div()
            .id("presenter-bar")
            .debug_selector(|| "presenter-bar".into())
            .px(px(theme::SPACE_MD))
            .pt(px(if stage == SessionStage::Presenting {
                0.
            } else {
                theme::SPACE_SM
            }))
            .pb(px(if stage == SessionStage::Presenting {
                0.
            } else {
                theme::SPACE_SM
            }))
            .flex()
            .when(!narrow, |bar| bar.flex_wrap())
            .items_center()
            .gap(px(theme::SPACE_SM));
        if narrow {
            bar = bar
                .flex_col()
                .child(identity.w_full())
                .child(div().w_full().flex().justify_center().child(timer));
        } else {
            bar = bar.child(identity).child(timer);
        }
        self.material
            .panel(p)
            .id("presenter-top-bar")
            .debug_selector(|| "presenter-top-bar".into())
            .flex_shrink_0()
            .flex()
            .flex_col()
            .child(bar.child(actions))
            .when_some(self.projection_status(p), |view, status| view.child(status))
            .into_any_element()
    }
}

impl Render for Presenter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preview = &self.data.home_preview;
        let home_frames = preview
            .frame
            .as_ref()
            .filter(|_| self.data.stage == SessionStage::Idle)
            .map(|frame| vec![(preview.token, frame.clone())])
            .unwrap_or_default();
        let home_active = home_frames.iter().map(|(key, _)| *key).collect::<Vec<_>>();
        self.home_textures.borrow_mut().sync(
            &home_frames,
            &home_active,
            self.data.workbench.budget.min(16 * 1024 * 1024),
            window,
            cx,
        );
        let mut prioritized = self
            .data
            .workbench
            .frames
            .iter()
            .filter(|(s, _)| *s != crate::workbench::Surface::Audience)
            .collect::<Vec<_>>();
        prioritized.sort_by_key(|(surface, _)| match surface {
            crate::workbench::Surface::Current => 0,
            crate::workbench::Surface::Media(_) => 1,
            crate::workbench::Surface::Next => 2,
            crate::workbench::Surface::Lookahead => 3,
            crate::workbench::Surface::Notes(_) => 3,
            crate::workbench::Surface::Thumbnail(_) => 3,
            _ => 4,
        });
        let mut frames = prioritized
            .into_iter()
            .map(|(surface, f)| (*surface, f.frame.clone()))
            .collect::<Vec<_>>();
        for frame in &self.data.workbench.media {
            frames.push((
                crate::workbench::Surface::Media(frame.slot_id()),
                frame.pixels().clone(),
            ));
        }
        frames.sort_by_key(|(surface, _)| match surface {
            crate::workbench::Surface::Current => 0,
            crate::workbench::Surface::Media(_) => 1,
            crate::workbench::Surface::Next => 2,
            crate::workbench::Surface::Lookahead => 3,
            crate::workbench::Surface::Notes(_) => 3,
            _ => 4,
        });
        let mut active = self.data.workbench.surfaces.clone();
        for (surface, _) in &frames {
            if !active.contains(surface) {
                active.push(*surface);
            }
        }
        active.retain(|surface| *surface != crate::workbench::Surface::Audience);
        active.sort_by_key(|surface| match surface {
            crate::workbench::Surface::Current => 0,
            crate::workbench::Surface::Media(_) => 1,
            crate::workbench::Surface::Next => 2,
            crate::workbench::Surface::Lookahead => 3,
            crate::workbench::Surface::Notes(_) => 3,
            _ => 3,
        });
        let crop_id = self.data.crop.as_ref().map(|crop| crop.id);
        if let Some(crop) = &self.data.crop {
            // Only the dialog is visible. Retire the prior sample before a rule
            // change so a failed upload cannot paint the previous rule's pixels.
            if self.had_crop_id != crop_id {
                self.textures
                    .borrow_mut()
                    .sync(&[], &[], self.data.workbench.budget, window, cx);
            }
            frames = crop::frames(crop);
            active = frames.iter().map(|(key, _)| *key).collect();
        }
        self.had_crop_id = crop_id;
        let browser_id = self.data.browser.as_ref().map(|data| data.browser.id);
        let browser_view = self.data.browser.as_ref().map(|data| data.view);
        let outline_count = self
            .data
            .browser
            .as_ref()
            .map_or(0, |data| data.outline.len());
        if self.browser_outline_focus.len() != outline_count {
            self.browser_outline_focus = (0..outline_count).map(|_| cx.focus_handle()).collect();
            self.browser_outline_reveals = (0..outline_count)
                .map(|_| ScrollReveal::for_handle(self.browser_outline_scroll.clone()))
                .collect();
            self.had_outline_focus = None;
        }
        let aux_outline_count = self.data.workbench.outline.len();
        let aux_generation = Some(self.data.workbench.generation);
        if self.aux_outline_focus.len() != aux_outline_count {
            self.aux_outline_focus = (0..aux_outline_count).map(|_| cx.focus_handle()).collect();
            self.aux_outline_reveals = (0..aux_outline_count)
                .map(|_| ScrollReveal::for_handle(self.aux_outline_scroll.clone()))
                .collect();
            self.had_aux_current_outline = None;
            self.had_aux_outline_focus = None;
        }
        if self.had_aux_generation != aux_generation {
            self.had_aux_generation = aux_generation;
            self.had_aux_current_outline = None;
            self.had_aux_outline_focus = None;
        }
        if self.data.workbench.auxiliary_view == crate::workbench::AuxiliaryView::Directory
            && self.data.workbench.current_outline != self.had_aux_current_outline
        {
            self.had_aux_current_outline = self.data.workbench.current_outline;
            if let Some(current_id) = self.data.workbench.current_outline
                && let Some(index) = self
                    .data
                    .workbench
                    .outline
                    .iter()
                    .position(|entry| entry.id == current_id)
            {
                self.aux_outline_reveals[index].scroll_into_view(window, cx);
            }
        } else if self.data.workbench.auxiliary_view != crate::workbench::AuxiliaryView::Directory {
            self.had_aux_current_outline = None;
            self.had_aux_outline_focus = None;
        }
        if browser_id != self.had_browser {
            // Thumbnail indexes acquire a new page meaning across browser identities.
            // Retire their rollback images before syncing any replacement frames.
            let retained_frames = frames
                .iter()
                .filter(|(surface, _)| !matches!(surface, crate::workbench::Surface::Thumbnail(_)))
                .cloned()
                .collect::<Vec<_>>();
            let retained_surfaces = active
                .iter()
                .copied()
                .filter(|surface| !matches!(surface, crate::workbench::Surface::Thumbnail(_)))
                .collect::<Vec<_>>();
            self.textures.borrow_mut().sync(
                &retained_frames,
                &retained_surfaces,
                self.data.workbench.budget,
                window,
                cx,
            );
        }
        self.textures
            .borrow_mut()
            .sync(&frames, &active, self.data.workbench.budget, window, cx);
        let l = self.locale;
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        self.material.update(
            self.data.theme,
            self.data.backdrop,
            dark,
            #[cfg(all(test, feature = "test-support"))]
            self.data.material_host,
            window,
        );
        let p =
            theme::palette_for_surface(self.data.theme, dark, self.material.uses_opaque_tokens());
        #[cfg(all(test, feature = "test-support"))]
        self.material.record_palette(p);
        let field_backdrop = self.material.field_backdrop(p);
        let stage = self.data.stage;
        let stage_label = match stage {
            SessionStage::Idle => l.text("stage-idle"),
            SessionStage::Ready => l.text("stage-ready"),
            SessionStage::Presenting => l.text("stage-presenting"),
        };
        let filename = self.data.filename.clone();
        let modal = self.data.modal.clone();
        let texture_error = self
            .textures
            .borrow()
            .error()
            .map(|error| l.error("wb-upload-error", error));
        let dismissible = texture_error.is_none() && self.data.error_dismissible;
        let error = texture_error.or_else(|| self.data.error.clone());
        let warning_count = self.data.document_warnings.len();
        if self.warning_dismiss_focus.len() != warning_count {
            self.warning_dismiss_focus = (0..warning_count).map(|_| cx.focus_handle()).collect();
        }
        let shell_warnings = self.data.shell_warnings.clone();
        let dirty = self.data.dirty;
        let save_error = self.data.save_error.clone();
        let modal_label = modal.as_ref().map(|modal| match modal {
            Modal::Settings => l.text("settings"),
            Modal::Displays(_) => l.text("displays"),
            Modal::Crop => l.text("crop-title"),
        });
        let title = titlebar::presenter_window_title(stage, modal_label, &filename, stage_label);
        let visible_title = titlebar::visible_titlebar_text(stage, modal.is_some());
        window.set_window_title(&title);
        let titlebar_platform = titlebar::TitlebarPlatform::current();
        let titlebar_layout = titlebar::TitlebarLayout::resolve(
            titlebar_platform,
            window.is_fullscreen(),
            window.window_decorations(),
            window.window_controls(),
        );
        #[cfg(all(test, feature = "test-support"))]
        {
            let active = window.is_window_active();
            *self.rendered_titlebar.borrow_mut() = Some(titlebar::TitlebarProbe {
                title: title.clone(),
                visible_title: visible_title.map(str::to_owned),
                active,
                colors: titlebar::TitlebarColors::resolve(p, active),
                layout: titlebar_layout,
                window_bg: p.window_bg,
            });
        }
        let titlebar_visible = titlebar_layout.visible;
        let layout_open = self.data.layout_menu.is_some();
        let surface_open = modal.is_some()
            || self.data.browser.is_some()
            || layout_open
            || self.data.start_menu
            || self.data.utility_menu.is_some();
        if surface_open && !self.had_modal {
            self.return_focus = if let Some(tools) = self.data.utility_menu {
                Some(self.utility_trigger_focus[usize::from(tools)].clone())
            } else if layout_open {
                Some(self.layout_trigger_focus.clone())
            } else {
                window.focused(cx)
            };
            window.focus(
                if let Some(crop) = &self.data.crop {
                    self.crop_initial_focus(crop)
                } else if self.data.utility_menu.is_some() {
                    &self.utility_focus[0]
                } else if layout_open {
                    &self.layout_row_focus
                        [self.data.layout_menu.as_ref().unwrap().selected_layout()]
                } else if self.data.start_menu {
                    &self.start_row_focus[self.start_mode_index()]
                } else if self.data.browser.is_some() {
                    &self.number_focus
                } else {
                    &self.modal_focus
                },
                cx,
            );
        }
        if surface_open
            && self.had_modal
            && (layout_open != self.had_layout_menu || browser_id != self.had_browser)
        {
            if let Some(menu) = &self.data.layout_menu {
                self.return_focus = Some(self.layout_trigger_focus.clone());
                window.focus(&self.layout_row_focus[menu.selected_layout()], cx);
            } else if self.data.browser.is_some() {
                if self.had_browser.is_none() {
                    self.return_focus = Some(self.progress_focus.clone());
                }
                window.focus(&self.number_focus, cx);
            } else if let Some(crop) = &self.data.crop {
                window.focus(self.crop_initial_focus(crop), cx);
            } else {
                window.focus(&self.modal_focus, cx);
            }
        }
        self.had_layout_menu = layout_open;
        if browser_view == Some(crate::workbench::BrowserView::Outline)
            && (self.had_browser_view != browser_view || self.had_browser.is_none())
            && let Some(data) = &self.data.browser
            && let Some(index) = data
                .outline
                .iter()
                .position(|entry| Some(entry.id) == data.current_outline)
                .or_else(|| data.outline.iter().position(|entry| entry.issue.is_none()))
        {
            window.focus(&self.browser_outline_focus[index], cx);
            self.browser_outline_reveals[index].scroll_into_view(window, cx);
        }
        self.had_browser_view = browser_view;
        self.had_browser = browser_id;
        let outline_focus = self
            .browser_outline_focus
            .iter()
            .position(|focus| focus.is_focused(window));
        if outline_focus != self.had_outline_focus {
            self.had_outline_focus = outline_focus;
            if !self.pointer_focus_active
                && let Some(index) = outline_focus
            {
                self.browser_outline_reveals[index].scroll_into_view(window, cx);
            }
        }
        let aux_outline_focus =
            if self.data.workbench.auxiliary_view == crate::workbench::AuxiliaryView::Directory {
                self.aux_outline_focus
                    .iter()
                    .position(|focus| focus.is_focused(window))
            } else {
                None
            };
        if aux_outline_focus != self.had_aux_outline_focus {
            self.had_aux_outline_focus = aux_outline_focus;
            if !self.pointer_focus_active
                && let Some(index) = aux_outline_focus
                && let Some(reveal) = self.aux_outline_reveals.get(index)
            {
                reveal.scroll_into_view(window, cx);
            }
        }
        let focused_tile = browser_id.and_then(|_| {
            self.browser_tile_focus
                .iter()
                .position(|focus| focus.is_focused(window))
        });
        if focused_tile != self.had_browser_tile {
            self.had_browser_tile = focused_tile;
            if !self.pointer_focus_active
                && let Some(index) = focused_tile
            {
                self.browser_tile_reveals[index].scroll_into_view(window, cx);
            }
        }
        // Keep the return handle alive until the deferred tree check owns it.
        // A handle alone does not mean its former button is still rendered.
        let return_focus = if !surface_open && self.had_modal {
            Some(
                self.return_focus
                    .take()
                    .unwrap_or_else(|| self.focus.clone()),
            )
        } else {
            None
        };
        if let Some(return_focus) = &return_focus {
            window.focus(return_focus, cx);
        }
        self.had_modal = surface_open;
        self.sync_font_picker(p, window, cx);
        if let Some(focused) = window.focused(cx) {
            let presenter = cx.weak_entity();
            // Auto-created button handles can outlive their removed element
            // (notably return_focus). Check the completed dispatch tree, after
            // the render/window lease ends. A newer focus choice wins.
            window.defer(cx, move |window, cx| {
                if window.focused(cx).as_ref() != Some(&focused) {
                    return;
                }
                if let Some(presenter) = presenter.upgrade() {
                    let presenter = presenter.read(cx);
                    let fallback = if presenter.data.utility_menu.is_some()
                        || presenter.data.browser.is_some()
                        || presenter.data.layout_menu.is_some()
                        || presenter.data.start_menu
                    {
                        presenter.contextual_focus.clone()
                    } else if presenter.had_modal {
                        presenter.modal_focus.clone()
                    } else {
                        presenter.focus.clone()
                    };
                    if !fallback.contains_focused(window, cx) {
                        window.focus(&fallback, cx);
                    }
                }
            });
        }
        if self.data.staging.is_none() {
            self.textures.borrow_mut().cancel_stage(cx);
        }
        let staging = self.data.staging.clone();
        let stage_cache = self.textures.clone();
        let stage_shell = self.shell.clone();
        let viewport = window.viewport_size();
        let home = stage == SessionStage::Idle && modal.is_none();
        // Margin between the full-bleed field and its panels; the field itself has
        // no inset band or outer stroke.
        let inset = if modal == Some(Modal::Settings) {
            if viewport.width < px(760.) { 8. } else { 16. }
        } else if viewport.width < px(800.) {
            4.
        } else if home {
            if viewport.width >= px(960.) && viewport.height >= px(600.) {
                24.
            } else {
                16.
            }
        } else {
            10.
        };
        let top_inset = if titlebar_visible { 4. } else { inset };
        let content_shell = div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .px(px(inset))
            .pb(px(inset))
            .pt(px(top_inset));
        let root = div()
            .id("presenter-root")
            .role(Role::Application)
            .aria_label(l.text("presenter-label"))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .text_color(rgb(p.body))
            .font(self.data.typography.font())
            .text_size(px(self.data.typography.size(16.)))
            .child(field_backdrop)
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |_, _, window, cx| {
                        if let Some(staging) = staging {
                            let result = stage_cache.borrow_mut().stage(
                                staging.attempt,
                                &staging.frames,
                                window,
                                cx,
                                crate::slide_surface::preupload,
                            );
                            cx.defer(move |cx| {
                                let _ = stage_shell.update(cx, |shell, cx| {
                                    shell.staging_status(staging.attempt, false, result, cx)
                                });
                            });
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .when(titlebar_visible, |view| {
                view.child(self.titlebar(
                    titlebar_platform,
                    titlebar_layout,
                    p,
                    visible_title,
                    window,
                ))
            })
            .capture_any_mouse_down(cx.listener(|this, _, _, _| {
                this.pointer_focus_active = true;
            }))
            .capture_any_mouse_up(cx.listener(|this, _, _, _| {
                this.pointer_focus_active = false;
            }))
            .on_mouse_up_out(
                gpui::MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.pointer_focus_active = false;
                }),
            )
            .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                this.pointer_focus_active = false;
                if this.crop_key(event, window, cx)
                    || this.utility_menu_key(event, window, cx)
                    || this.layout_menu_key(event, window, cx)
                    || this.start_mode_key(event, window, cx)
                    || this.outline_key(event, window, cx)
                {
                    cx.stop_propagation();
                    return;
                }
                if this.number_key(event, window, cx) {
                    cx.stop_propagation();
                    return;
                }
                if this.font_search_key(event, window, cx) {
                    return;
                }
                if this.data.modal == Some(Modal::Settings)
                    && (this.data.preferences.panel.recording.is_some()
                        || this.data.preferences.panel.edit.is_some())
                {
                    let key = event.keystroke.unparse();
                    let text = event.keystroke.key_char.clone().or_else(|| {
                        (event.keystroke.key.len() == 1).then(|| event.keystroke.key.clone())
                    });
                    actions::dispatch(&this.shell, Intent::SettingsKey { key, text }, cx);
                    cx.stop_propagation();
                }
            }))
            .on_key_down(cx.listener(|_, event: &gpui::KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                if key == "tab" {
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    cx.stop_propagation();
                }
            }));
        if let Some(modal) = modal {
            if modal == Modal::Crop {
                return root
                    .track_focus(&self.modal_focus)
                    .key_context("FerroStageCropDialog")
                    .child(
                        content_shell.child(self.modal_surface(p, self.crop_panel(p, window, cx))),
                    )
                    .into_any_element();
            }
            if modal == Modal::Settings {
                return root
                    .track_focus(&self.modal_focus)
                    .key_context("FerroStageModal")
                    .child(content_shell.child(self.settings_panel(
                        p,
                        viewport.width.into(),
                        inset,
                    )))
                    .into_any_element();
            }
            if let Some(panel) = &self.data.displays {
                return root
                    .track_focus(&self.modal_focus)
                    .key_context("FerroStageModal")
                    .child(content_shell.child(self.modal_surface(
                        p,
                        crate::display_settings::view::panel(
                            self,
                            panel,
                            l,
                            p,
                            false,
                            f32::from(window.viewport_size().width) - 32.,
                        ),
                    )))
                    .into_any_element();
            }
            unreachable!("all modal drawing branches handled above");
        }
        let drop_target = self.shell.clone();
        let document_open = stage != SessionStage::Idle;
        let mut body = if document_open {
            let mut content = div()
                .id("presenter-content")
                .debug_selector(|| "presenter-content".into())
                .relative()
                .flex_1()
                .min_h_0()
                .py(px(if stage == SessionStage::Presenting {
                    theme::SPACE_SM
                } else {
                    theme::SPACE_MD
                }))
                .px(px(0.))
                .gap(px(8.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .child(self.workbench_panel(p, window, cx)),
                );
            let warnings = !self.data.document_warnings.is_empty();
            if self.data.needs_crop_confirmation && self.data.stage == SessionStage::Ready
                || self.data.held_crop_reload
            {
                // The notice's wrapper anchors the floating warnings above it. The
                // stack stays first in tree order so warning focus precedes the notice.
                content = content.child(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .when(warnings, |view| {
                            view.child(self.document_warning_flags(p, true))
                        })
                        .child(self.crop_hint(p)),
                );
            } else if warnings {
                content = content.child(self.document_warning_flags(p, false));
            }
            content
        } else {
            self.home_content(p, error.is_some(), window)
        };

        let mut error_banner = error.map(|error| {
            div()
                .id("presenter-error")
                .debug_selector(|| "presenter-error".into())
                .flex_shrink_0()
                .role(Role::Alert)
                .flex()
                .items_center()
                .gap(px(8.))
                .pl(px(12.))
                .pr(px(4.))
                .py(px(4.))
                .rounded(px(theme::RADIUS))
                .border_l_4()
                .border_color(rgb(p.error))
                .bg(rgb(p.error_wash))
                .child(
                    div()
                        .flex_shrink_0()
                        .size(px(20.))
                        .rounded_full()
                        .bg(rgb(p.error))
                        .text_color(rgb(p.sheet_solid))
                        .text_size(px(self.ui_text_size(12.)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child("!"),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_normal()
                        .text_color(rgb(p.error))
                        .child(error),
                )
                .when(dismissible, |view| {
                    view.child(
                        self.button(
                            "dismiss-error".into(),
                            "×".into(),
                            true,
                            false,
                            Intent::DismissError,
                            p,
                        )
                        .flex_shrink_0()
                        .aria_label(l.text("dismiss-error")),
                    )
                })
        });
        if document_open && let Some(banner) = error_banner.take() {
            body = body.child(banner);
        }
        // Both workbench gaps and multi-paper home expose the bare field, so
        // status lines always sit on their own notice paper.
        let status_line = |mark: u32| self.material.notice(p, mark);
        for (index, warning) in shell_warnings.into_iter().enumerate() {
            body = body.child(
                status_line(p.warning)
                    .id(SharedString::from(format!("shell-warning-{index}")))
                    .debug_selector(move || format!("shell-warning-{index}"))
                    .flex_shrink_0()
                    .text_color(rgb(p.warning))
                    .child(div().flex_1().min_w_0().whitespace_normal().child(warning)),
            );
        }
        if dirty {
            let message = div().flex_shrink_0().text_color(rgb(p.warning)).child(
                save_error
                    .map(|error| l.error("save-error", error))
                    .unwrap_or_else(|| l.text("unsaved").into()),
            );
            let retry = div().flex_shrink_0().child(self.button(
                "retry-save".into(),
                l.text("retry-save").into(),
                true,
                false,
                Intent::RetrySave,
                p,
            ));
            body = body.child(
                status_line(p.warning)
                    .flex_wrap()
                    .child(message.flex_1().min_w_0())
                    .child(retry),
            );
        }
        let side_pad = if viewport.width < px(800.) { 12. } else { 8. };
        let body = if document_open {
            body.into_any_element()
        } else {
            let home_scroll = self.home_scroll.clone();
            let thumb_color = self.material.control_edge_color(p);
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("presenter-content")
                        .debug_selector(|| "presenter-content".into())
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.home_scroll)
                        .flex()
                        .flex_col()
                        .items_center()
                        .px(px(side_pad))
                        .pt(px(8.))
                        .pb(px(16.))
                        .child(body.flex_shrink_0()),
                )
                .child(
                    div()
                        .id("home-scroll-indicator")
                        .debug_selector(|| "home-scroll-indicator".into())
                        .absolute()
                        .top(px(theme::SPACE_SM))
                        .bottom(px(theme::SPACE_SM))
                        .right(px(2.))
                        .w(px(theme::SPACE_XS))
                        .child(
                            gpui::canvas(
                                |_, _, _| (),
                                move |bounds, _, window, _| {
                                    let max_y = f32::from(home_scroll.max_offset().y);
                                    let viewport_h = f32::from(home_scroll.bounds().size.height);
                                    if max_y > 1.0 && viewport_h > 1.0 {
                                        let content_h = viewport_h + max_y;
                                        let track_h = f32::from(bounds.size.height);
                                        let thumb_h = (track_h * (viewport_h / content_h))
                                            .clamp(24.0_f32.min(track_h), track_h);
                                        let progress = (-f32::from(home_scroll.offset().y) / max_y)
                                            .clamp(0.0, 1.0);
                                        let thumb_y = f32::from(bounds.origin.y)
                                            + (track_h - thumb_h) * progress;
                                        window.paint_quad(
                                            gpui::fill(
                                                gpui::Bounds::new(
                                                    gpui::point(bounds.origin.x, px(thumb_y)),
                                                    gpui::size(bounds.size.width, px(thumb_h)),
                                                ),
                                                thumb_color,
                                            )
                                            .corner_radii(px(theme::PILL_RADIUS)),
                                        );
                                    }
                                },
                            )
                            .size_full(),
                        ),
                )
                .into_any_element()
        };
        let content_shell = content_shell
            .when(document_open, |view| {
                view.child(self.command_bar(p, window))
            })
            .when(!document_open, |view| {
                if let Some(banner) = error_banner {
                    view.child(
                        div()
                            .w_full()
                            .flex_shrink_0()
                            .px(px(side_pad))
                            .pt(px(4.))
                            .pb(px(4.))
                            .child(banner),
                    )
                } else {
                    view
                }
            })
            .child(body)
            .when(document_open, |view| {
                view.child(self.tools_panel(p, window))
            });
        root.track_focus(&self.focus)
            .on_drop::<ExternalPaths>(move |paths, _, cx| {
                if let Some(path) = paths.paths().first() {
                    actions::dispatch(&drop_target, Intent::Import(path.clone()), cx);
                }
            })
            .child(content_shell)
            .when(self.data.browser.is_some(), |view| {
                view.child(self.contextual_host(
                    self.page_browser_panel(p, window, cx),
                    self.contextual_anchor.get(),
                    gpui::Anchor::BottomLeft,
                ))
            })
            .when(layout_open, |view| {
                view.child(self.contextual_host(
                    self.layout_menu_panel(p, window),
                    self.layout_anchor.get(),
                    // The header trigger opens its menu downward.
                    gpui::Anchor::TopRight,
                ))
            })
            .when(self.data.start_menu, |view| {
                view.child(self.contextual_host(
                    self.start_mode_panel(p, window),
                    self.start_anchor.get(),
                    gpui::Anchor::BottomLeft,
                ))
            })
            .when_some(self.data.utility_menu, |view, tools| {
                view.child(self.contextual_host(
                    self.utility_menu_panel(p),
                    self.utility_anchor[usize::from(tools)].get(),
                    if tools {
                        gpui::Anchor::BottomRight
                    } else {
                        gpui::Anchor::TopRight
                    },
                ))
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::button_kind;
    use crate::actions::Intent;
    use crate::theme::{ButtonKind, DARK, LIGHT, Tint};

    #[test]
    fn segmented_track_controls_stay_transparent_at_rest_and_standalone_controls_keep_single_fill()
    {
        let track_intents = [
            Intent::ToggleFontPicker,
            Intent::BeginSettingEdit("general.ui_font_size"),
            Intent::EditSetting("general.ui_font_family", String::new()),
            Intent::EditSetting("general.ui_font_size", "16".into()),
            Intent::PresenterMenu(true),
            Intent::ReturnPosition,
            Intent::ClearReturnPosition,
            Intent::CropLayout {
                id: 1,
                layout: ferrostage_document::NotesLayout::None,
            },
            Intent::GridDensity {
                column: true,
                value: 2,
            },
            Intent::BrowserMode {
                id: 1,
                mode: crate::workbench::PageNumberMode::Content,
            },
            Intent::BrowserView {
                id: 1,
                view: crate::workbench::BrowserView::Thumbnails,
            },
            Intent::Black,
            Intent::White,
            Intent::Tool(crate::workbench::Tool::Laser),
        ];

        for intent in &track_intents {
            let kind = button_kind(intent, false, false);
            assert!(
                matches!(
                    kind,
                    ButtonKind::Segment | ButtonKind::Black | ButtonKind::White | ButtonKind::Tool
                ),
                "{intent:?} must resolve to a segmented ButtonKind, got {kind:?}"
            );
            for p in [LIGHT, DARK] {
                for glass in [false, true] {
                    for enabled in [false, true] {
                        let style = p.button(kind, enabled, false, glass);
                        assert_eq!(
                            style.fill,
                            Tint::TRANSPARENT,
                            "{intent:?} unselected must not double-darken over segmented track"
                        );
                    }
                }
            }
        }

        // Standalone utility / navigation buttons keep a single control fill.
        for intent in [
            Intent::Home,
            Intent::Open,
            Intent::Settings,
            Intent::Displays,
            Intent::Escape,
            Intent::ResetPreferences(false),
            Intent::PresenterMenu(false),
        ] {
            let kind = button_kind(&intent, false, false);
            assert_eq!(kind, ButtonKind::Utility, "{intent:?} standalone kind");
            for p in [LIGHT, DARK] {
                for glass in [false, true] {
                    let style = p.button(kind, true, false, glass);
                    assert_eq!(
                        style.fill,
                        p.control.resolve(p.sheet_solid, glass),
                        "{intent:?} standalone fill"
                    );
                }
            }
        }

        // Home primary Open PDF vs secondary Open PDF when a preview is selected.
        assert_eq!(button_kind(&Intent::Open, true, false), ButtonKind::Primary);
        assert_eq!(
            button_kind(&Intent::Open, false, false),
            ButtonKind::Utility
        );
    }
}
