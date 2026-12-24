# Component Guidelines

A "component" is a GPUI view or element, not a React function component. There are no props objects and no JSX.

## Rules

- One view owns one window role (`WindowRole`).
- The audience view's render input is `AudienceProjectionSnapshot`.
- The presenter view may also read `ferrostage_document::SlideNotes`.
- Video is a `ferrostage_media::SharedFrame` drawn as a BGRA image. Do not embed a child window.
- Stable element ids, once GPUI is linked. Do not rebuild identity from a translated label.

## Native dependency boundary

Task07 links the approved maintained tagged GPUI source through an optional feature. Follow [Maintained Dependencies](maintained-dependencies.md) and ADR-001/008; do not substitute the historical unpatched route or link a second GPUI stack. Pure/default checks remain separate from GPUI native compilation and running-window verification.

## Forbidden

- React, `dioxus`, `egui`, or a webview for the slide surface.
- crates.io `gpui` 0.2.x.
- Reading the PDF file from a view. Ask `ferrostage-pdf` / `ferrostage-render`.

## Presenter design source

Root `DESIGN.md` defines the `style:native-glass (terracotta)` presenter theme (`ADR-012`: one warm-orange accent hue on neutral OS-native surfaces; no synthesized gradient blobs, no `ground_shadow` layers, no per-element blur, and no Windows `WindowBackgroundAppearance::Blurred` / HyperGlass). Home, workbench and settings consume the single `crates/ferrostage-ui/src/theme.rs` token layer (6 palette groups: `LIGHT`, `DARK`, `OLED`, plus pre-composited `alpha == 1.0` `opaque()` fallbacks; 4px semantic spacing constants `SPACE_XS..SPACE_XXL`; desktop radius ladder `CHECK_RADIUS = 4px`, `CONTROL_RADIUS = 6px`, `PANEL_RADIUS = 8px`, `PILL_RADIUS = 999px` for explicit micro-badge exceptions). `control_edge` (`>= 3.0:1`) is kept distinct from decorative `border`/`divider` hairlines. The selected color scheme (`system`, `light`, `dark`, `black`) and OS-stratified `general.backdrop` (`mica`, `mica_alt`, `vibrancy`, `solid`) are persisted independently; unsupported hosts (`Windows < 22621`, unknown build, Linux) hide the backdrop picker and cross-platform valid enums degrade honestly to `Solid Fallback` without mutating saved preferences. Never theme PDF/media pixels or pass settings/theme/material controllers to `AudienceProjectionSnapshot`. Source token contrast evidence does not establish native UI verification.

Surfaces come from `presenter/material.rs` only, following the zero-`unsafe` 7-tier R1 priority chain (High Contrast → OLED Pure Black `#000000` → User `Solid` / Reduce Transparency → Unsupported Host `< 22621`/Linux → Cross-platform Unsupported Backdrop → Windows Polarity Mismatch Fallback → Windows 11 `>= 22621` `MicaBackdrop`/`MicaAltBackdrop` or macOS `Vibrancy`). `field_backdrop()` paints a transparent root when native glass is active and solid `window_bg` under opaque/OLED fallback. `panel()` is a shadow-free L1 Surface Wash with `1px` hairline border. `notice()` is an in-flow status strip. `floating()` is an opaque (`alpha == 1.0`), shadow-free L2 overlay with a `1px` `overlay_edge` border; use it for menus, toasts, tooltips and dialogs. Text never sits directly on an unwashed glass root. Button faces use desktop `CONTROL_RADIUS` (`6px`) without default outlines; input-like controls (`control_edge`), sliders, thumbnail frames, and black/white blanking swatches use explicit high-contrast boundaries. Group mutually exclusive or related choices with `segmented()` (`PANEL_RADIUS = 8px` track with `1px` border and `CONTROL_RADIUS = 6px` inner segments; unselected segments keep `Tint::TRANSPARENT`). Floating overlays that share a corner with in-flow notices are anchored to the notice rather than stacked over it. `theme.rs` contrast tests verify all 6 groups over their locked reference grounds (`#F3F3F3` / `#202020` / `#000000`), keeping text `>= 4.5:1`, `control_edge` and focus/selection marks `>= 3.0:1`, and OLED / `opaque()` / L2 overlays at `alpha == 1.0`.

### Idle home composition

`Presenter::home_content` consumes captured `PresenterData`, derives recent basenames and shortest distinguishing parent-path suffixes (`settings_panel::distinguishing_parent_labels`) without filesystem reads, and retains the three-entry recent limit and original import paths. Idle fills the window with neutral Surface Wash zones separated by `1px` hairlines (no nested card-in-card boxes): `home-brand` as the sole visible `FerroStage` brand heading on Idle Home (the integrated titlebar stays an empty drag strip on Home), Settings/Displays/Open header, a recent list left of a flexible PDF preview (`340px` font-scaled with `32px` gap at `>= 1000px`, `280px` with `16px` gap in `[840px, 1000px)`), then a compact key-value configured-output/start-mode preparation row with no template middots (`·`). Below a font-scaled `840px` viewport threshold, stack history before preview with `16px` section spacing so the preview header remains above the fold in small windows. Place `home-open-selected` (sole primary CTA when a preview is selected, demoting Open PDF to secondary) and conditional `home-preview-retry` in the `home-preview-header` alongside the title and selected filename above the thumbnail, with the full path below the image and a thin right-edge `home-scroll-indicator` painted whenever `home_scroll` overflows vertically. Keep home scroll/focus anchors and Settings → Displays → Open → recent → selected-document Open → Retry keyboard order. The footer describes configuration, not live audience output. It omits document header/timer/Start footer; Ready/Presenting retain those controls and their existing state. Keep common import/topology/save feedback and Retry inside the scrollable home column.

Single-click and keyboard (`Enter`/`Space`/accessibility) recent activation dispatches `Intent::HomePreview`, not Import; an explicit left mouse double-click on a recent row (`click_count >= 2`) or activating `home-open-selected` dispatches `Intent::Import`. Initially select the first recent document. `shell/home_preview.rs` reads and extracts structure off the UI thread, then prepares/renders/aborts a candidate on the existing single PDF worker, never committing it. Preview cannot alter session/history/watches/audience. Token checks, candidate aborts and immediate pixel retirement isolate rapid selection, history removal, import and shutdown. Keep empty, loading, read/renderer failure and retry states. Preserve PDF colors/aspect ratio through the shared texture/surface implementation; no filesystem/PDF work in view rendering.

Capture each recent path's display-ready successful-open time with the same first-three projection. Each recent item is a compact flat list row separated by `1px` hairlines with a fixed `3px` left terracotta selection indicator bar (`p.accent` when selected, transparent slot otherwise, replacing manual `✓`), `p.selection` wash, basename, shortest distinguishing parent suffix (expanding upward past matching leaf directories and eliding long shared prefixes), and `tnum` minute timestamp. Format persisted UTC seconds in local time at minute resolution; missing, negative or unrepresentable values use localized unknown copy. Do not tail-truncate dates, read filesystem metadata or invent legacy dates. Keep untouched raw import paths, full-path tooltip/focus disclosure and accessible activation labels containing both path and time. Test known/unknown times, same-leaf-directory disambiguation, actual row input and column geometry using ordinary-window font preferences; native visual smoke remains a separate check.

Shared activation owns stable identity, focus, disabled guards and deferred mouse/Enter/Space/accessibility dispatch; home-specific faces must not change shared button geometry. Full recent paths must be available to both pointer and keyboard users, with full-path accessible labels. Test actual input, modal focus return, bounded natural-width Open/rows, 320x240 scrolling, and preserved document-stage header/notes geometry. Do not infer native visual quality from headless geometry tests.

Home retains its own control focus handles and uses GPUI scroll anchors inside the home scroll container so keyboard traversal can reach controls outside the current viewport. A focus-handle assertion alone is insufficient: at 320x240 the focused control's rendered bounds must also lie in the visible client area. Keep document-stage Tab routing unchanged.

## Interface typography and session-control composition

### 1. Scope / Trigger

Changes to interface fonts, settings composition, loaded-document header/progress or Start/Stop controls must preserve root DESIGN and the shared native activation boundary.

### 2. Signatures

`theme::Typography::resolve(&GeneralSettings, &[String])` resolves family/missing-state/size scale; `font()` and `size(role)` are Presenter UI consumers. `Shell::ui_fonts` caches installed names; collect the sorted family list once when constructing the shell and reuse it for the font picker, home, workbench, numeric readouts and Identify. With no installed override, prefer the modern OS variable/system sans stack (`Segoe UI Variable Text` / `Segoe UI Variable Display` / `Microsoft YaHei UI` on Windows, `SF Pro Text` / `SF Pro Display` / `PingFang SC` on macOS, falling back to `.SystemUIFont`). Presenter production sources and `DESIGN.md` enforce a positive two-weight whitelist (`FontWeight::NORMAL` / `400` and `FontWeight::SEMIBOLD` / `600` only) verified by `crates/ferrostage-ui/tests/style_guard.rs`. Never ask the text renderer to resolve an absent primary family during a paint. `Presenter::tools_panel` composes the single session/navigation/tool strip. `Intent::PresenterMenu(bool)` selects Drawing (`true`) or More (`false`); `presenter::utility_menu` supplies rows and keyboard traversal through the shared contextual host.

### 3. Contracts

Capture resolved typography in Presenter data, including tooltip consumers. Scale interface roles by base size / 16. Home uses the presenter display font; presentation timing uses 30px `SEMIBOLD` tabular digits from the resolved presenter family, and the leading wall clock uses the same numeric font at 14px. The local clock uses a Surface Wash inset well (`READOUT_RADIUS = 6px`), and the central readout uses `Material::readout` with `1px` border. The local clock and dial disappear together. The presentation status and time share a left edge; measure a signed three-digit minute sample in the numeric font to reserve the column. Expose the localized readout through a Timer role and keep keyboard activation on its adjacent actions. Preserve threshold colors, state marks, and existing session behavior. Never apply these preferences to PDF/raster notes/audience pixels; the 32px integrated presenter titlebar keeps a fixed 12px text size (using `titlebar-*` palette tokens) so larger interface scales never clip it, while decoupling the native OS window title (always full stage-aware title for taskbar and Alt+Tab) from the deduplicated visible titlebar text (empty drag strip on Idle Home, concise `"FerroStage"` on Workbench and Modals). The font selector shows the resolved UI family and highlights the keyboard candidate with a `3px` terracotta left bar. Its focused, single-line platform input supports selection, paste and IME composition. The field captures clipboard text at the paste event. Editing and browsing only update the open picker. Enter after composition or clicking a result applies the chosen family through the existing preferences transaction. Escape returns focus to the trigger, while Tab and Shift+Tab continue through the settings controls. An empty result leaves the saved family intact.

Recent-file rows also retain their natural content height in the settings flex column. Do not shrink a filename/path pair to its minimum control height: at a saved larger UI font, the path can overflow and be clipped even after scrolling it into view. The owning settings scroll handles excess height; verify the path's rendered bounds against its row and viewport.

Settings category rows reuse the shared activation target (`CONTROL_RADIUS = 6px`), expose their selected state with `p.selection` wash and a `3px` left terracotta indicator bar (`p.accent`), and keep symmetric padding so text centers stay within one logical pixel across selection and wrapping. All settings categories (including Displays) share one uniform `theme::SETTINGS_WIDTH` (`960px`) body cap so switching categories never shifts the centered shell, header, navigation rail, or feedback strip horizontally; Displays keeps its side-by-side topology/card layout at wide widths (`width >= 760px`). Settings controls align to desktop `8px`/`6px`/`4px` radii, 4px spacing, and `control_edge` (`>= 3:1`) boundaries without nested box clutter. Preserve all category controls and history semantics. Local restart notes and save/Retry feedback remain truthful. Setting rows must not flex-shrink below their label/help content; use the existing host scroll for overflow rather than clipping helper text at the hairline. Recent settings rows do not acquire the home row's preview action or top-three cap.

For every document-open state, one Start/Stop action shares a navigation group with Previous/Next when steps exist. Retain the no-step route and busy guards. Session face uses a geometric play/stop icon plus explicit text. Progress sits between Previous and Next (`CONTROL_RADIUS = 6px`) and remains `Intent::Jump`. Render the current logical slide separately as 26px semibold tabular accent-text digits, reserve its width from the total digit count, and keep the total and optional overlay step secondary. Do not parse translated labels for numeric identity or animate page changes. Full logical/step/physical detail is accessible and available on pointer/focus, without reflowing the activation target. Focus detail and hover tooltip are mutually exclusive when both pointer and keyboard focus occupy the control. Explicit progress focus handles opt into Tab eligibility. Blanking swatches (`CHECK_RADIUS = 4px`) sit inside a fixed `20x20` ring slot with permanent symmetric `1px` `control_edge` borders across Light, Dark, and OLED Pure Black, plus elevated selection lift and `2px` focus ring without width shift; tool selection is derived from actual state and includes text/indicator, not color alone.

All three document-open bottom-bar states (normal Ready, resumable Ready `start-resume`/`start-restart`, and Presenting) unify visible button face height strictly to `44px` (`SESSION_CONTROL = CONTROL = 44.0`, `<= 1px` row variance at default font size; outer focus padding separate), scaling uniformly at enlarged UI font sizes without clipping 2-line resumable labels. Single-line Ready `start` uses `theme::START_WIDTH` (`136px`), reserving `theme::SESSION_WIDTH` (`208px`) and `theme::RESTART_WIDTH` (`144px`) for 2-line resumable `start-resume`/`start-restart`. In Ready, `tools_panel` estimates single-row width with CJK/ASCII glyph weights (`bottom_bar_layout`) and adaptively collapses Pen/Highlighter/Eraser/Clear into the shared `[laser | drawing-tools]` segmented control (with chevron and active-tool indicator dot, staying collapsed while the Drawing menu is open) whenever expanded controls would wrap, engaging compact `SPACE_SM` horizontal padding on tight widths; when expanded, `tool-group` and `clear-strokes` stay paired inside an atomic `annotation-group` so `clear-strokes` never orphan-wraps alone. When `Start` is disabled specifically because no audience display is assigned (`NoAudience`), render a clickable and keyboard-focusable `bottom-bar-displays-shortcut` directly beside `start-reason` that opens Displays and hides automatically once Start is enabled or Presenting begins. Top command bar right-side global utilities group inside an `8px` `presenter-utility-group` separated from `document-options` by a `1px` divider. More contains Home/Open/Settings; Drawing contains Pen/Highlighter/Eraser/Clear. Laser, Previous/Next, progress, black/white, Layout and display access remain direct. Ready keeps its management controls. Menu rows retain import/busy guards, skip disabled rows on arrows/Tab/Home/End, activate once on Enter/Space, and consume Escape/outside dismissal with focus restoration.

`Presenter::workbench_panel` orders Current left, Next upper-right, original Notes lower-right for `WorkbenchLayout::Standard` (`StartMode::Dual` and `Single`). `WorkbenchLayout::NotesFirst` (`StartMode::DualNotes`, width >= 800) renders `notes-panel` as the full-height left column, `column-split`, then `previews-column` holding captioned `current-pane`, `row-split` and captioned `next-pane`. Both layouts keep the ids `current-pane`, `next-pane` and `notes-panel`; stacked widths always use the Standard order. Pane captions use `Presenter::pane_caption`. The start-mode menu (`start-mode-menu`, rows `start-mode-row-{0..2}` for Dual, DualNotes, Single) takes `contextual_focus` as its open-menu focus fallback and captures arrow keys through `Presenter::start_mode_key`: Up/Down/Tab/Shift+Tab/Home/End move between rows, Enter/Space select once (not on key repeat or while busy), Escape closes; arrows never reach slide navigation while it is open. Each Notes wrapper is full-width, `flex_shrink_0()` and `aspect_ratio(frame.width / frame.height)`; use the current or retained frame geometry, with 16:9 only while no raster geometry exists. Multiple Notes keep their ordered natural heights inside the existing scroll. Never apply interface font preferences to their pixels or add extracted-text rendering. Pane ratios and drag persistence follow [State Management](state-management.md#manual-navigation-and-original-notes-workbench).

### 4. Validation / Error Matrix

| Condition | Result |
| --- | --- |
| Requested font unavailable | System/CJK fallback plus local notice; saved request is retained |
| Future/read-only settings or busy state | Existing disabled/edit guards, no unchecked mutation |
| Ready/busy/no steps | Correct session control remains; busy Start cannot create transaction/run timer |
| Progress focused or hovered | Full detail discoverable without moving the control |
| Jump text edited but not confirmed | Committed page stays unchanged |
| Modal or conditional control closes/disappears | Restore valid focus, retain exactly-once deferred activation |
| Presenting utility menu or disabled Open row | Preserve contextual key consumption and eligibility; no underlying page advance |

### 5. Good / Base / Bad Cases

Good: real settings input changes actual captured Presenter typography and survives store readback; a page-progress click opens the original jump flow. Base: defaults preserve document content and the home brand. Bad: grow a detail row on focus, accidentally remove a tracked control from Tab order, or leave a second full-width Start footer.

### 6. Tests Required

Retain real input tests `settings_fonts_filter_apply_size_restore_and_history_through_real_input`, `workbench_controls_jump_directly_and_keep_note_pages_private`, and `workbench_session_strip_survives_empty_steps_and_busy_start`, plus existing home/focus/notes/privacy regressions. Run normal-window native core/visual smoke separately from headless checks. Do not add size/DPI/performance matrices to this polish work without user request.

Keep real More/Drawing keyboard, Escape and focus-return tests and multiple original-raster geometry tests from `shell/presenter_layout_tests.rs`. Check Ready versus Presenting session-control geometry and direct/menu action membership without changing shared activation semantics. Native fullscreen/standing readability remains a separate acceptance item.

### 7. Wrong vs Correct

Wrong: style independent copies of Start/progress and global text without respecting state or role boundaries. Correct: one session strip, captured role-aware typography, common stable activation IDs and original Intents. Do not infer native visual quality or installed-font behavior from passing headless tests.

## Synchronous window creation

The pinned GPUI App::open_window draws the first frame synchronously. During a Shell entity update, creating a presenter whose render calls Shell::read panics because the controller is already leased. Prepare the minimal rendered data from the current controller borrow, pass it into the presenter, and refresh it from model notifications after the update ends. Keep commands on WeakEntity<Shell>; do not clone the entire controller or document into the view. Audience remains snapshot-only.

Regression evidence must exercise real GPUI open_window/first draw or an actual native launch. A successful policy helper test or compilation cannot establish safe entity borrowing. Preserve the failing runtime receipt and bind the retest to the rebuilt executable. Do not add a broad catch-unwind or skip first rendering to hide this error.

Window removal can also synchronously invoke App::on_window_closed before the calling Shell update releases its entity lease. Defer controller mutation from that callback until the current update completes, carrying the original WindowId and applying the existing current-versus-retired identity check at consumption time. Test actual GPUI removal under a coordinator lease, including timeout rollback and replaced-window cleanup. Do not suppress the callback, swallow the panic or relax placement confirmation.

The shell owns explicit application exit: closing a pending/retired window during topology cancellation or migration must not trigger last-window automatic quit. Closing the current presenter is an intentional user exit; closing the audience safely stops projection while retaining the presenter. A zero-screen state waits for topology recovery without creating an audience or exiting implicitly.

The shell also owns the foreground tasks that await its recurring timer, document read, and file-chooser result. Retain their cancellable task handles and cancel them synchronously on intentional presenter exit and application quit, before the platform dispatcher is destroyed. A weak entity or request-token check after an await is insufficient: resuming that check already posts a platform wake. Keep those checks for results delivered while the application is alive. Cancelling a foreground continuation does not promise interruption of an already running filesystem read or synchronous teardown of the native dialog. Closing an audience or retiring a replacement must keep the live shell poller running. Test pending timer/topology, read and chooser delivery after actual GPUI shutdown, and verify the active application still handles them normally. Native close acceptance separately rejects late dispatcher invalid-handle diagnostics even when process exit is zero; do not suppress those errors or extend platform-package patches to hide them.

Shell task cancellation and platform callback retirement are different boundaries. A platform callback may arrive after its GPUI Window has been removed even when Shell has cancelled every owned task. The maintained GPUI callback registration group must share the owning-window lifetime check, including a second check when deferred work executes. Preserve live callback errors and neutral return values for retired input/hit-test requests. Tests retain the actual platform window/callback, remove the GPUI Window, then deliver callbacks; live leased-window controls must still expose errors. A clean close in one run cannot erase a later failing callback or replace full post-exit log review.

Intercept native title-bar close requests through `Window::on_window_should_close`, return false to prevent the Windows default OS-first destruction, and schedule removal of that original handle after the callback/window lease ends. Let the existing deferred closed observer classify the original WindowId; do not duplicate role policy or remove synchronously from the should-close callback. A real GPUI close-request regression proves interception and coordinator behavior; a source-bound native retest must separately reject double-destruction/invalid-handle diagnostics.

Input actions may run while GPUI has leased the originating window. Dispatch shared shell intents after that event update completes, before requesting activation, opening/replacing windows or closing projection. Do not call AnyWindowHandle::update on the same leased window from its key/mouse/accessibility callback. Exercise real input dispatch (keyboard and mouse), not only direct controller methods, and retain presenter-owner activation confirmation before a chooser.

## Focused control activation and import eligibility

An enabled focused presenter button consumes unmodified Enter/Space before global presentation shortcuts. A Space binding for Next must still work when no control owns that key. Disabled controls are skipped by keyboard navigation and cannot dispatch through mouse, keyboard or accessibility. Test actual GPUI focus/key dispatch rather than invoking the button callback directly. Keep modal consumption ahead of global commands and retain the shared deferred coordinator dispatch boundary.

The same import eligibility contract controls Open buttons, global Open actions, chooser creation and direct imports. Presenting or an incompatible window transaction must not open a chooser that can only reject its result later. An audience-origin intent that needs to show a refusal first confirms the current presenter is active, then shows the localized reason there. It must never place that message on the audience or weaken begin_import validation.

Page-browser input editing must run before configurable global navigation bindings. The focused mode-aware page-number editor supports selection/caret, replacement, Delete/Backspace, Home/End and plain-text paste; editing only locates a target. Valid Enter/Go submits one direct jump. Stop, Swap and Escape dismissal discard input without changing the committed page. Whole-thumbnail activation jumps once; hover and cancelled presses are inert. There is no staged preview/commit state. Preserve core StopPresentation semantics and cover actual Shell/input dispatch, including navigation after dismissal.

## Contextual page browser

The browser also supports `BrowserView::{Thumbnails,Outline}`, independent from `PageNumberMode`. `Intent::BrowserView { id, view }` renews interaction identity while preserving numeric draft/target; `BrowserOutlineJump { id, entry_id }` resolves the current mapped entry before the existing guarded submit. Directory rows use complete wrapped titles, 24px second-level indentation, fixed page columns and textual current-section status. The source/mapping contract is [PDF Chapter Directory](../backend/pdf-outline.md).

Outline keeps the contextual browser open with grid scheduling disabled. Retire invisible thumbnail frames, surface targets, pending work and Presenter cache; keep requested keys until scheduling detects the changed request set and advances the worker epoch. Hidden density/grid intents cannot mutate or navigate. New documents reset view, same-document reopen remembers it. Per-id renewal inside one opening must preserve the original invoker focus. Directory key capture owns Tab/Shift+Tab, row arrows/Home/End and Enter/Space; non-row activation dispatches the existing ActivateButton action because global configurable-key interception can suppress bubble handlers. Numeric editor keys retain their own capture behavior. Real GPUI dispatch tests must prove one activation, inactive hover/cancelled press, stale callback rejection, visible current-row reveal and focus restoration.

### 1. Scope / Trigger

Progress and the Jump shortcut open one presenter-owned contextual surface above the toolbar. Preserve workbench rendering, Settings/Displays modal handling and snapshot-only audience ownership.

### 2. Signatures

`ContextualSurface::PageBrowser(PageBrowser)` is Shell-owned; browser identity includes a per-open id and document generation. `NumberEdit` owns ASCII text, selection anchor and cursor. `Intent::BrowserMode { id, mode: PageNumberMode }` changes local numbering; `BrowserEdit { id, edit }` edits a target; `BrowserJump { id, page }` submits a tile and `BrowserSubmit { id }` commits the editor through the same interaction guard. `GridDensity { column, value }` updates one dimension through an atomic paired preference apply. `CloseContextual` dismisses without navigation. Presenter captures `BrowserData` and uses its contextual host rather than reading Shell during synchronous first draw.

### 3. Contracts

The browser has Content (default) and PDF original numbering above its editor. `workbench::PageNumberMode::{Content,Pdf}` and `BrowserEntry { page: PhysicalPage, content_number: Option<usize> }` define the pure shared projection: Content enumerates actual `slide_map.steps()`, PDF enumerates all physical positions with None for excluded notes. Never divide totals by two, parse arbitrary labels as numeric identity, collapse overlay steps, or reuse `DocumentOverrides.physical_pages` for numbering. Input range, captions, target conversion/reveal, group movement and scheduling consume that same interpretation. Every committed target still requires current content-map membership before `JumpTo(PhysicalPage)`. Entering recognized notes in PDF mode shows 备注页不可投影, disables Jump and never redirects. Valid edits only reveal a group; current page, typed target and focused tile remain separate. Whole-content-tile activation dispatches once.

Column/row choices are 1..=4, default 4x4 and at most 16 visible slots. PDF-mode notes consume visible slots as non-projectable text placeholders and never request thumbnail raster data. Only selectable content entries request thumbnails with matching physical-page/generation/crop identity. `grid_columns` and `grid_visible_pages = columns * rows` commit together through existing preference persistence. Nonrectangular/tall legacy settings are labeled custom and remain unchanged on opening or unrelated save. First row choice retains columns; first column choice uses min(4, ceil(old_visible/old_columns)) rows. No schema or budget increase.

Numbering changes preserve a valid physical target by converting its visible number, or reset invalid input to the current page; they renew browser interaction identity so queued old edits/clicks cannot cross interpretations. Reopen/same-file reload remembers document-session numbering; new document import resets to Content. Numbering works with read-only settings, does not save, mutate grouping, call ReconfigureDocument or clear ink/timing.

On a browser interaction-identity change, retire Presenter GPU thumbnail cache entries as well as Workbench frames/requests before ordinary cache synchronization. `picture()` can fall back to a cached frame, so clearing only model frames permits old physical pixels under a remapped slot caption. Use the existing cache retention boundary and preserve non-thumbnail surfaces. Seed the actual Presenter cache in a regression, switch numbering before replacement rasters arrive and require Rendering/no prior image in the remapped slot.

Outside dismissal consumes the click instead of reaching slides/tools; Escape closes once without Stop. Track browser per-open identity, not only an any-surface-open flag: repeated Jump and Settings/Displays-to-browser transitions focus/select the numeric editor; browser-to-modal transitions focus the modal. Preserve focus during ordinary edits/density/tile traversal within the same browser id. Reveal newly focused scroll-list/grid controls (auxiliary chapter directory, page-browser directory/thumbnails, layout menu, and home scroll controls) through `ScrollReveal::scroll_into_view` (minimal vertical scroll only when off-screen, leaving already-visible items stationary) rather than top-snapping `ScrollAnchor::scroll_to`, and suppress focus-triggered scrolling while a pointer press is active so frames painted between mouse-down and mouse-up never shift the target hitbox out from under the cursor and swallow clicks. A focus-handle assertion or browser-only on_focus subscription does not establish visible keyboard focus; tests must deliver the scheduled frame, check bounds inside the scroll viewport, and exercise across-frame mouse press/release clicks. Restore a valid invoker focus after closure. Stop/Home/Swap/replacement discard stale edit/target state. Closed browser has no requested or retained UI thumbnail surfaces; stale generation/map/crop work must be retired.

### 4. Validation / Error Matrix

| Input/state | Required result |
| --- | --- |
| Empty, zero, overflow or beyond active mode count | Local mode-specific range feedback, no jump |
| Physical page excluded as notes | 备注页不可投影, Jump disabled, no projection or redirect |
| Numbering changed with pending old edit/tile action | Convert/reset target; stale action rejected, no jump or ink loss |
| Valid edit, hover or cancelled press | Committed page unchanged |
| Valid Enter/Go or tile activation | One direct jump, close and focus restoration |
| Stale id/generation or busy transaction | No navigation or preference mutation |
| Read-only settings / failed save | No read-only mutation / effective values with Unsaved and Retry |

### 5. Good / Base / Bad Cases

Good: 2 columns x 3 rows persists as columns=2/count=6 and updates only browser layout until explicit jump. Base: old columns=4/count=13 opens as custom without writeback. Bad: normalize old count on open, navigate on typing/hover, or let Escape stop presentation.

### 6. Tests Required

Exercise actual GPUI input dispatch for caret/selection/paste and conflicting navigation bindings, successful submit, notes rejection, tile cancellation and outside/Escape focus recovery. Retain `page_browser_jump_refocuses_editor_after_modal_and_reopen` so switching/reopening surfaces cannot leave the numeric editor unfocused. Cover Content/PDF mapping for irregular notes, overlays and plain PDFs; target conversion/invalid reset; stale mode identities; session reopen/reset/reload; no ink/timer/grouping changes and no note thumbnail requests. Check paired preference readback with unknown TOML leaves, save failure/read-only behavior, legacy counts and real-deck request/frame retirement. Normal-window native observations remain separate from headless tests; no size/DPI matrix is implied.

### 7. Wrong vs Correct

Wrong: reuse the old global digit accumulator with a decorative border, keep duplicate full-page grid/Jump flows, or attach independent image/caption callbacks. Correct: a focused native editor, one contextual host and one explicit activation path, with captured render data and guarded typed intents.


### Native focus and save-feedback recovery
When a focused presenter control disappears (modal Close/Commit, Start/Stop, Retry after success), restore a valid focus target in the same presenter so Tab and presentation shortcuts remain usable without a mouse click. Preserve existing valid button focus; do not steal audience focus as a side effect of unrelated model updates. Cover actual GPUI focus/key dispatch across removal, not only stored focus handles.

A failed settings save is one unsaved-state message with Retry. A successful Retry clears the corresponding stale persistence error while retaining unrelated current errors. Runtime role changes survive persistence failure; durable role changes require successful read-back. Native FileShareRead-lock evidence is distinct from mocked save errors.

## Layout and navigation contextual menu

### 1. Scope / Trigger

The loaded-workbench Layout & navigation trigger opens an upward menu without replacing the workbench. It shares the contextual state, backdrop and dismissal lifecycle with the page browser. Settings/Displays retain their existing flows.

### 2. Signatures

`ContextualSurface::LayoutNavigation { id: u64, generation: DocumentGeneration, error: Option<String> }` stores open identity and local error. `Shell::layout_menu_open()` and `reconfigure_layout(id, DocumentOverrides, cx)` own guarded eligibility and changes; `presenter::layout_navigation::LayoutMenuData` captures requested/detected layout, annotation presence and local errors. `Presenter::contextual_host` accepts trigger bounds and anchor alignment. `PresentationState::has_annotations() -> bool` is a read-only query for any stroke with at least one point on any page or a live laser, not only current-page snapshot strokes.

### 3. Contracts

The menu has five entries: Automatic, No split, Identify independent notes pages, Check projection crop, and Reset pane proportions. The last action resets the active layout; notes-free proportions stay session-only as defined in state-management.md. In Presenting, the rule controls are read-only; the inspection entry remains available. New `DocumentOverrides::default()` uses `layout=Some(NotesLayout::None)`, independent-note recognition true and physical grouping false. Automatic is explicit `layout=None`; its detected directional label must be independent of the selectable rows. The five whole-page/directional choices live in the presenter-only crop check. The menu keeps its compact controls and excludes the physical-navigation checkbox. Browser numbering is independent of those overrides. Use localized labels/helpers and retain real document/structure warnings without a Debug dump.

Identical overrides close immediately without document building, core reconfiguration or clearing frames/annotations. Deferred selection carries the per-open menu id and requires its captured generation to match current state. Actual change builds a candidate document/descriptor, gets core acceptance, assigns the session document, invalidates frames, publishes the updated projection and closes. Failure preserves effective state/checks and keeps a local error in the open menu. Overrides remain session-only. When any annotations exist, explain the unchanged core clear-on-reconfiguration effect before activation; the getter must not report empty strokes or retained empty per-page containers as visible ink.

Anchor the menu right-aligned 8px above its measured trigger with a 12px viewport margin. Use a preferred 320px width, existing palette, >=44px row targets, one reserved check column and visible focus. Internal scrolling handles unavailable vertical space without reflowing the workbench. Arrow/Home/End and Tab navigate visible menu controls, Enter/Space activates once, Escape/outside dismiss without Stop/click-through, and focus returns to the trigger. Opening another contextual surface, Stop/Home/Swap/replacement dismisses old menu state.

### 4. Validation / Error Matrix

| State/action | Expected behavior |
| --- | --- |
| Choose current layout | Close only, strokes/frames unchanged |
| Choose another layout or flip a toggle in Ready | Apply immediately, close, correct checks on reopen; recheck consent when effective settings change |
| Start with unconfirmed same-page candidate | Open the crop check before creating the audience window; Cancel/Escape returns to Ready |
| Inspect during Presenting | Sample browsing remains private; crop edits are disabled |
| Candidate/core rejection | Old state retained, menu stays open with local error |
| Annotation on another page | Clear-on-change notice still visible |
| Empty erased-stroke list | No false ink notice |
| Pending native transaction | No mutation or underlying shortcut leakage |
| Escape/outside/ordinary menu navigation | No Stop, slide advance or drawing |

### 5. Good / Base / Bad Cases

Good: a fresh document checks No split; explicit Auto can report detected Right without requiring a selectable Right row. Base: selecting the current requested layout does not erase off-page annotations. Bad: always reconfigure on selection, show raw true/false/Debug values, or infer all-document annotations from the current audience snapshot.

### 6. Tests Required

Use real GPUI input for the five visible entries, arrows/Tab/Home/End wrap, Enter/Space, apply/reopen, independent-note recognition, outside/Escape and focus recovery. Deleted rows have no hidden focus or action target. Reactivating each drawing/pointer tool returns to internal neutral Navigate, ends live strokes/laser, and needs no standalone Navigate button. Exercise same-layout no-op, induced transaction failure and off-page annotation notice. Retain browser mutual exclusion, independent-notes privacy, core reconfiguration semantics and first-render borrow regressions. Default core tests cover the read-only getter; normal-window native screenshots establish actual menu placement/live visual result separately.

### 7. Wrong vs Correct

Wrong: add a second modal system, save document overrides as global settings, change core clear policy or expose note state to audience. Correct: captured menu data in the existing contextual host, checked session overrides and a minimal core annotation-presence query, with deferred Shell commands and no new UI/IO core dependencies.

## Presenter-only crop confirmation

Use the existing presenter modal host with a session-local draft. Inspect whole page or an equal split with notes on the left, right, top or bottom. The active document’s effective rule initializes the draft. Show the aspect-ratio suggestion separately. The sample selector walks mapped content steps without dispatching presentation navigation. Independent note pages remain private when Whole page is selected.

First Start, Resume and Restart share the pre-window check. A normal PDF or correctly paired independent notes can start directly. Require current sample pixels before confirming; errors remain in the draft with a retry. A menu confirmation applies without starting. Cancellation discards the draft and neither publishes a new crop nor starts an audience transaction. Preserve annotations when effective crop is unchanged.

The single render worker routes presenter-only samples by request identity. A superseded reply must not make an older sample confirmable. Candidate reloads preserve the old public document while review is outstanding; strict generation and reversible upload/commit checks still apply.

## Presenter projection status

Normal Ready/Presenting projection status takes no extra row below the top bar. Show the compact row only for output problems (`failed`) or covered-output recovery (`restore`, including black/white blanking), preserving the stage/timer hierarchy and leaving the underlying selected/settled status data unchanged. `projection-status` uses `Role::Status`, a stable accessibility id and an explicit `aria_label(summary)`; GPUI does not derive this name from child text. Native UIA must expose the real summary. `projection-location` reuses the Displays action; `projection-restore` appears only while blanked and uses the shared accessible button/focus path. No status row is rendered on the audience.

Use the selected/settled/covered-readiness contracts in [PDF playback](pdf-playback.md), including ordinary pages and full transition settlement. Keep generic output-problem text for graphics diagnostics because a successful immediate transition fallback can also report a warning; never claim old pixels were retained solely because that warning exists.

## Return-position footer controls

`return-position` and `clear-return-position` appear only for a valid session anchor inside one atomic non-wrapping segmented group (`return-position-group`) using the shared accessible button/input path. `return-position` keeps the exact overlay in its target label, and `clear-return-position` renders as a compact `×` segment (`>= 44px` tall, `aria_label` and tooltip carrying the full localized clear copy) separated by a `1px` hairline so jumping never injects two wide standalone buttons or splits Return from Clear. Constrain the navigation group to the available width and allow clean group-boundary wrapping only when extreme narrow widths or enlarged fonts genuinely exceed one row (including when Resume/Restart and Return/Clear coexist); no action may be clipped outside the ordinary window. Default Alt+Left and configured alternatives respect editor/modal/menu input ownership; Backspace and Escape keep their existing roles. Removing a focused Return after successful paint must leave normal Right/Backspace navigation usable. See the exact display/retry contracts in [State management](state-management.md).

## Presenter pane click and About changelog

### 1. Scope / Trigger

A completed left click in the presenter current pane, next pane, or notes content dispatches one existing `Intent::Next`. Settings > About toggles a local changelog. `display.audience_click_to_advance` stays an audience-only policy. Layout menus, the page grid, and outline rows still do not advance the underlying page.

### 2. Signatures

`WorkbenchView::advance_on_click(&self, event: &gpui::ClickEvent, cx: &mut gpui::App)` dispatches `Intent::Next` only for `ClickEvent::Mouse` whose down and up buttons are both `MouseButton::Left`. Bind it with `on_click` on `current-pane` and `next-pane` in both the Notes-first and Standard branches, and on the inner `notes-content` of `notes-panel`.

The interactive current picture (`picture(Surface::Current, true)`) calls `cx.stop_propagation()` on left mouse-down when `tool != Tool::Navigate`, and after `Intent::Media` when Navigate hits a media slot. Next and Notes pictures stay non-interactive. `Intent::Next` still maps to `PresentationCommand::NextStep`.

Handle `Intent::ToggleChangelog` in `Shell::dispatch_preference` before `_ => return false`. A handled arm falls through to `true`, so the intent is consumed. It flips `PanelState.changelog_open`. `about::VERSION` is `env!("CARGO_PKG_VERSION")`. `about::CHANGELOG: &[(&str, &str)]` is newest-first `(heading, locale key)`.

### 3. Contracts

One completed click inside the pane, including captions, letterbox, the rendering placeholder, and the empty-notes line, advances one Beamer content step. A second completed click may advance again. Mouse-down alone, a non-left button, keyboard `ClickEvent`, and mouse-up outside the clicked pane do not advance. Wheel and scrollbar dragging inside `notes-panel` scroll; `overflow_y_scroll` stays on that outer id. Splitter drag, toolbar buttons, the page grid, and outline rows are unchanged.

Ready and Presenting advance. Idle, an open Settings modal, any contextual surface, and a pending transaction do not. Blank mode does not block. The last step stays. Notes pages stay off the audience content map. The audience toggle does not gate these panes, and these clicks do not write that setting. Width below 800 px uses the stacked Standard layout; both layouts bind the same three click targets.

GPUI paints parent listeners before children and bubbles children first. `stop_propagation()` on the picture's mouse-down keeps the pane from recording a pending click, so the pane `on_click` does not fire. Each mouse event starts with propagation enabled, so that stop does not cancel the picture's own mouse-up. Do not also dispatch `Next` from the picture: a Navigate click that is not a media hit must reach the pane exactly once.

`PanelState.changelog_open` is panel UI state, not a settings key. The About button id is `about-changelog`, label key `about-changelog` (更新日志 / Changelog), and it is the first About child. The same button toggles the log. Entries render only while the flag is true, one block per `CHANGELOG` row, debug id `changelog-{version}`, heading equal to the version string, paragraph `locale.text(key)`. The five existing About rows and `about-repository-link` stay after the log. Opening is offline. Category changes and `dismiss_preferences` clear the flag. The toggle applies only when `modal == Some(Modal::Settings)` and the category is About.

Product version lives only in `[workspace.package].version`. `CHANGELOG[0].0` must equal `VERSION`. Headings are exactly `1.3.0`, `1.2.1`, `1.2.0`, `1.1.1`, `1.1.0`, `1.0.0`. Paragraphs live in `about-changelog-1-3-0` through `about-changelog-1-0-0` in both `zh-CN` and `en-US`, with identical keys. Do not add a second version constant or fetch the log.

### 4. Validation & Error Matrix

| Condition | Result |
| --- | --- |
| Completed left click on current, next, or notes content | One `Intent::Next`; existing `NextStep` rules |
| Mouse-down only, non-left, keyboard click, or release outside | No navigation |
| Pen, highlighter, eraser, or laser on the current slide | Drawing or pointer only; no `Next` |
| Navigate hit on a current-slide media slot | `Intent::Media` once; no `Next` |
| Drawing tool selected, click on next pane or notes | Still one `Next` |
| Settings modal, contextual surface, pending transaction, or Idle | No navigation |
| Blank mode | Next still applies |
| `audience_click_to_advance = false` | Presenter panes still advance; audience clicks do not |
| `ToggleChangelog` while Settings > About is open | Flip `changelog_open`; no network and no settings write |
| `ToggleChangelog` in any other modal or category | Flag unchanged; intent still consumed |
| Category change or Settings dismiss | `changelog_open = false` |
| Settings open | Workbench is not rendered; `Intent::Next` still must not advance |

### 5. Good / Base / Bad Cases

Good: Standard and Notes-first each advance from current, next, and notes, and the last step stays. Base: a placeholder with no frame still advances from the pane click. Bad: a second `Next` from the picture, a persisted changelog flag, or a presenter click that writes `audience_click_to_advance`.

### 6. Tests Required

`presenter_preview_and_notes_clicks_advance_one_step` drives GPUI mouse down/up on `surface-Current`, `next-pane`, and `notes-content`: outside release, right click, pen, full-rect media, contextual `PresenterMenu`, pending `RecoverPresenter`, Settings plus direct `Intent::Next`, blank, and `StartMode::DualNotes`. Assert the audience toggle stays false.

The About test clicks `about-changelog`, asserts static ids `changelog-1.3.0` through `changelog-1.0.0`, asserts no opened URL, toggles the log closed, then shows that `settings-category-general` clears the flag and removes the About button. Assert `VERSION == CHANGELOG[0].0` and the `1.3.0` / `1.0.0` strings in both locales. `catalogs_have_identical_keys` must keep passing.

### 7. Wrong vs Correct

Wrong: bind `on_click` only on the picture, stop propagation for every current-slide click, or treat presenter panes as gated by the audience toggle. Also wrong: store the changelog in settings, hardcode a second product version, or let a layout-menu or grid click advance because the pane handler exists.

Correct: pane-level completed left clicks call the existing `Intent::Next`, the interactive picture stops propagation only for drawing tools and media hits, and the changelog is local About UI state whose first heading matches `CARGO_PKG_VERSION`.
