//! Presenter-owned document and exact-key render scheduling. No GPUI/native handles.
use ferrostage_core::{
    AudienceProjectionSnapshot, AudienceStage, AudienceVisual, BgraFrame, DocumentGeneration,
    NormalizedRect, PhysicalPage, PresentationState,
};
use ferrostage_document::{DocumentOverrides, LoadedDocument};
use ferrostage_pdf::{DocumentMetadata, DocumentStructure, PixelSize};
use ferrostage_render::{RenderHandle, RenderPriority, RenderRequest, RequestId};
use std::collections::HashMap;

/// Numbering is local browsing state, independent of document overlay grouping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageNumberMode {
    #[default]
    Content,
    Pdf,
}
/// Presenter-only browsing preference, reset when a different document is opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrowserView {
    #[default]
    Thumbnails,
    Outline,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrowserEntry {
    pub page: PhysicalPage,
    /// One-based position in the ordered navigable content steps; None means notes.
    pub content_number: Option<usize>,
}
impl PageNumberMode {
    pub fn entries(self, map: &ferrostage_core::SlideMap, page_count: usize) -> Vec<BrowserEntry> {
        let steps = map.steps();
        match self {
            Self::Content => steps
                .iter()
                .enumerate()
                .map(|(index, page)| BrowserEntry {
                    page: *page,
                    content_number: Some(index + 1),
                })
                .collect(),
            Self::Pdf => {
                let numbers: HashMap<_, _> = steps
                    .iter()
                    .enumerate()
                    .map(|(index, page)| (*page, index + 1))
                    .collect();
                (0..page_count)
                    .map(|index| {
                        let page = PhysicalPage(index);
                        BrowserEntry {
                            page,
                            content_number: numbers.get(&page).copied(),
                        }
                    })
                    .collect()
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Navigate,
    Laser,
    Pen,
    Highlighter,
    Eraser,
}
/// Presenter workbench composition, derived from the presentation mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkbenchLayout {
    /// Current left; Next upper-right; Notes lower-right.
    #[default]
    Standard,
    /// Notes left; Current upper-right; Next lower-right.
    NotesFirst,
    /// A document with no notes: Current and Next only.
    Previews,
}

impl WorkbenchLayout {
    pub fn for_mode(mode: ferrostage_settings::StartMode) -> Self {
        match mode {
            ferrostage_settings::StartMode::DualNotes => Self::NotesFirst,
            ferrostage_settings::StartMode::Dual | ferrostage_settings::StartMode::Single => {
                Self::Standard
            }
        }
    }

    /// Fraction of the presenter width given to the Current preview.
    pub fn current_width(self, settings: &ferrostage_settings::PresenterSettings) -> f64 {
        match self {
            Self::Standard => 1. - settings.next_slide_ratio,
            Self::NotesFirst => 1. - settings.effective_notes_first_notes_ratio(),
            Self::Previews => 0.7,
        }
    }

    /// The two persisted ratios this layout's dividers edit.
    pub fn ratios(self, settings: &ferrostage_settings::PresenterSettings) -> (f64, f64) {
        match self {
            Self::Standard => (settings.next_slide_ratio, settings.notes_ratio),
            Self::NotesFirst => (
                settings.notes_first_notes_ratio,
                settings.notes_first_current_ratio,
            ),
            Self::Previews => (0.3, 0.),
        }
    }
}

/// User-selected view inside the Previews Layout Auxiliary Pane (session-only; never persisted).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AuxiliaryMode {
    #[default]
    Directory,
    Lookahead,
}

/// Effective content rendered in the Previews Layout Auxiliary Pane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AuxiliaryView {
    #[default]
    None,
    Directory,
    Lookahead(PhysicalPage),
}

/// Returns the navigable content step two positions after `page`, if it exists.
pub fn lookahead_step(map: &ferrostage_core::SlideMap, page: PhysicalPage) -> Option<PhysicalPage> {
    let steps = map.steps();
    let index = steps.binary_search_by_key(&page.0, |p| p.0).ok()?;
    steps.get(index.checked_add(2)?).copied()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    Audience,
    Current,
    Next,
    Lookahead,
    Notes(usize),
    /// Private sample for the presenter's crop confirmation dialog.
    CropSample(usize),
    Thumbnail(usize),
    Prefetch(usize),
    Media(u64),
}
#[derive(Clone)]
pub struct ReadyFrame {
    pub request: RenderRequest,
    pub frame: BgraFrame,
}
#[derive(Clone)]
pub struct DocumentSession {
    pub metadata: DocumentMetadata,
    pub structure: DocumentStructure,
    pub document: LoadedDocument,
}
impl DocumentSession {
    pub fn build(metadata: DocumentMetadata, structure: DocumentStructure) -> Result<Self, String> {
        let document = LoadedDocument::load(&metadata, &structure).map_err(|e| e.to_string())?;
        Ok(Self {
            metadata,
            structure,
            document,
        })
    }
    pub fn reconfigure(&mut self, options: DocumentOverrides) -> Result<LoadedDocument, String> {
        LoadedDocument::build(&self.metadata, &self.structure, options).map_err(|e| e.to_string())
    }
}

#[derive(Default)]
pub struct Workbench {
    pub document: Option<DocumentSession>,
    pub frames: Vec<(Surface, ReadyFrame)>,
    // Draft pixels share the worker and its epoch, but never join the normal presentation.
    crop_requests: Vec<RenderRequest>,
    crop_frames: Vec<(Surface, ReadyFrame)>,
    crop_failed: Vec<RenderRequest>,
    pending: HashMap<u64, (Surface, RenderRequest)>,
    failed: Vec<RenderRequest>,
    requested: Vec<(Surface, RenderRequest)>,
    epoch: u64,
    pub tool: Tool,
    pub grid: bool,
    pub grid_start: usize,
    pub page_number_mode: PageNumberMode,
    pub browser_view: BrowserView,
    pub audience_target: Option<PixelSize>,
    pub presenter_target: Option<PixelSize>,
    pub surface_targets: HashMap<Surface, PixelSize>,
    pub render_ms: f64,
    /// Next-pane share for this open document only; never persisted as settings.
    pub previews_ratio: Option<f64>,
    /// Selected Auxiliary Pane mode for this open document only; never persisted.
    pub auxiliary_mode: AuxiliaryMode,
    /// Set by `Shell` while crop confirmation temporarily suppresses Previews Layout.
    pub previews_suppressed: bool,
}
impl Workbench {
    /// Whether the active document is eligible for `Previews Layout` scheduling.
    pub fn is_previews_layout(&self) -> bool {
        !self.previews_suppressed
            && self.document.as_ref().is_some_and(|session| {
                ferrostage_document::notes_crop(session.document.layout).is_none()
                    && session
                        .document
                        .notes_mapping
                        .iter()
                        .all(|mapping| mapping.notes_pages.is_empty())
            })
    }

    /// Resolves what the Auxiliary Pane should display while `Previews Layout` is active.
    pub fn auxiliary_view_for_previews(&self, current_page: PhysicalPage) -> AuxiliaryView {
        let Some(session) = &self.document else {
            return AuxiliaryView::None;
        };
        let has_directory = !session.document.outline.is_empty();
        let lookahead = lookahead_step(&session.document.slide_map, current_page);
        match (has_directory, lookahead, self.auxiliary_mode) {
            (true, Some(page), AuxiliaryMode::Lookahead) => AuxiliaryView::Lookahead(page),
            (true, _, _) => AuxiliaryView::Directory,
            (false, Some(page), _) => AuxiliaryView::Lookahead(page),
            (false, None, _) => AuxiliaryView::None,
        }
    }

    /// Resolves the effective Auxiliary Pane content for the current workbench layout.
    pub fn auxiliary_view(&self, current_page: PhysicalPage) -> AuxiliaryView {
        if self.is_previews_layout() {
            self.auxiliary_view_for_previews(current_page)
        } else {
            AuxiliaryView::None
        }
    }

    /// Returns the `+2` page that should be rendered onto `Surface::Lookahead`, if any.
    pub fn lookahead_page(&self, current_page: PhysicalPage) -> Option<PhysicalPage> {
        match self.auxiliary_view(current_page) {
            AuxiliaryView::Lookahead(page) => Some(page),
            AuxiliaryView::None | AuxiliaryView::Directory => None,
        }
    }

    /// Natural aspect ratio (`width / height`) of `page` with `crop`, derived from PDF geometry.
    pub fn page_aspect(&self, page: PhysicalPage, crop: NormalizedRect) -> Option<f32> {
        let session = self.document.as_ref()?;
        let meta = session.metadata.pages.get(page.0)?;
        let width = meta.width_points * crop.w;
        let height = meta.height_points * crop.h;
        (width.is_finite() && height.is_finite() && width > 0. && height > 0.)
            .then_some((width / height).clamp(0.35, 4.0))
    }

    /// Strictly retires `Surface::Lookahead` frames, targets, and pending requests
    /// without touching `Current`, `Next`, or `Prefetch` surfaces.
    pub fn retire_lookahead(&mut self) {
        self.frames
            .retain(|(surface, _)| *surface != Surface::Lookahead);
        self.surface_targets
            .retain(|surface, _| *surface != Surface::Lookahead);
        self.pending
            .retain(|_, (surface, _)| *surface != Surface::Lookahead);
        // Keep `requested` intact until `schedule` compares it so advancing the
        // epoch still cancels any Lookahead work queued in the raster worker.
    }

    #[cfg(feature = "gpui")]
    pub(crate) fn failed_surfaces(&self) -> Vec<Surface> {
        self.requested
            .iter()
            .filter(|(_, request)| {
                self.failed
                    .iter()
                    .any(|failed| same_pixels(*request, *failed))
            })
            .map(|(surface, _)| *surface)
            .collect()
    }
    /// Natural size comes from PDF geometry. Using the returned raster's
    /// rounded aspect to size its own pane can alternate target height by 1 px.
    #[cfg(feature = "gpui")]
    pub(crate) fn note_aspects(&self) -> Vec<(usize, f32)> {
        let Some(session) = &self.document else {
            return Vec::new();
        };
        let mut notes: Vec<_> = self
            .requested
            .iter()
            .copied()
            .chain(
                self.frames
                    .iter()
                    .map(|(surface, frame)| (*surface, frame.request)),
            )
            .filter_map(|(surface, req)| {
                let Surface::Notes(index) = surface else {
                    return None;
                };
                let page = session.metadata.pages.get(req.page.0)?;
                Some((
                    index,
                    page.width_points * req.crop.w / (page.height_points * req.crop.h),
                ))
            })
            .collect();
        notes.sort_by_key(|&(index, _)| index);
        notes.dedup_by_key(|(index, _)| *index);
        notes
    }
    #[cfg(feature = "gpui")]
    pub(crate) fn retire_thumbnails(&mut self) {
        self.frames
            .retain(|(surface, _)| !matches!(surface, Surface::Thumbnail(_)));
        self.surface_targets
            .retain(|surface, _| !matches!(surface, Surface::Thumbnail(_)));
        self.pending
            .retain(|_, (surface, _)| !matches!(surface, Surface::Thumbnail(_)));
        // Keep requested until schedule compares it: changing the epoch must
        // still cancel work already queued in the raster worker.
    }
    pub fn requested_surfaces(&self) -> Vec<Surface> {
        self.requested
            .iter()
            .filter_map(|(surface, _)| {
                (!matches!(surface, Surface::CropSample(_))).then_some(*surface)
            })
            .collect()
    }

    #[cfg(any(feature = "gpui", test))]
    pub(crate) fn failed_thumbnails(&self) -> Vec<usize> {
        self.requested
            .iter()
            .filter_map(|(surface, request)| match surface {
                Surface::Thumbnail(index)
                    if self
                        .failed
                        .iter()
                        .any(|failed| same_pixels(*request, *failed)) =>
                {
                    Some(*index)
                }
                _ => None,
            })
            .collect()
    }

    #[cfg(feature = "gpui")]
    pub(crate) fn retry_failed_current(&mut self) {
        self.failed.retain(|failed| {
            !self.requested.iter().any(|(surface, wanted)| {
                matches!(surface, Surface::Current | Surface::Audience)
                    && same_pixels(*wanted, *failed)
            })
        });
    }
    pub fn clear_frames(&mut self) {
        self.frames.clear();
        self.crop_frames.clear();
        self.crop_requests.clear();
        self.crop_failed.clear();
        self.pending.clear();
        self.failed.clear();
        self.requested.clear();
    }
    pub fn frame(&self, surface: Surface) -> Option<&ReadyFrame> {
        let frames = if matches!(surface, Surface::CropSample(_)) {
            &self.crop_frames
        } else {
            &self.frames
        };
        frames.iter().find(|(s, _)| *s == surface).map(|(_, f)| f)
    }
    pub fn bytes(&self) -> usize {
        self.frames
            .iter()
            .chain(&self.crop_frames)
            .map(|(_, f)| f.frame.allocation_bytes())
            .sum()
    }
    #[cfg(feature = "gpui")]
    pub(crate) fn set_crop_requests(&mut self, requests: Vec<RenderRequest>) {
        self.pending
            .retain(|_, (s, _)| !matches!(s, Surface::CropSample(_)));
        self.crop_failed.clear();
        self.crop_frames.clear();
        self.crop_requests = requests;
    }
    #[cfg(feature = "gpui")]
    pub(crate) fn crop_request_failed(&self) -> bool {
        !self.crop_failed.is_empty()
    }
    pub fn request(
        &mut self,
        worker: &RenderHandle,
        surface: Surface,
        request: RenderRequest,
    ) -> Result<(), String> {
        if self.frame(surface).is_some_and(|f| f.request == request)
            || self
                .pending
                .values()
                .any(|(s, r)| *s == surface && *r == request)
            || if matches!(surface, Surface::CropSample(_)) {
                self.crop_failed.contains(&request)
            } else {
                self.failed.contains(&request)
            }
        {
            return Ok(());
        }
        let RequestId(id) = worker.submit(request).map_err(|e| e.to_string())?;
        crate::perf::mark!(
            "perf_submit",
            id,
            surface = ?surface,
            generation = request.generation.0,
            page = request.page.0,
            epoch = request.epoch,
            width = request.target_px.width,
            height = request.target_px.height
        );
        self.pending.insert(id, (surface, request));
        Ok(())
    }
    pub fn poll(&mut self, worker: &RenderHandle) -> Vec<String> {
        let mut errors = Vec::new();
        while let Ok(event) = worker.results().try_recv() {
            let Some((surface, expected)) = self.pending.remove(&event.id.0) else {
                continue;
            };
            if event.request != expected {
                continue;
            }
            match event.outcome {
                Ok(result) if result.id == event.id && result.request == expected => {
                    crate::perf::mark!(
                        "perf_result",
                        id = event.id.0,
                        surface = ?surface,
                        generation = expected.generation.0,
                        page = expected.page.0,
                        epoch = expected.epoch,
                        cache_hit = result.cache_hit,
                        render_us = result.render_duration.map(|d| d.as_micros() as u64)
                    );
                    if let Some(duration) = result.render_duration {
                        self.render_ms = duration.as_secs_f64() * 1000.;
                    }
                    let frames = if matches!(surface, Surface::CropSample(_)) {
                        &mut self.crop_frames
                    } else {
                        &mut self.frames
                    };
                    frames.retain(|(s, _)| *s != surface);
                    frames.push((
                        surface,
                        ReadyFrame {
                            request: expected,
                            frame: result.frame,
                        },
                    ));
                }
                Ok(_) => errors.push("Raster result identity mismatch".into()),
                Err(ferrostage_render::RenderError::Cancelled) => {}
                Err(error) => {
                    if matches!(surface, Surface::CropSample(_)) {
                        self.crop_failed.push(expected);
                    } else {
                        self.failed.push(expected);
                        errors.push(error.to_string());
                    }
                }
            }
        }
        errors
    }
    pub fn requests(
        &mut self,
        state: &PresentationState,
        settings: &ferrostage_settings::PresenterSettings,
    ) -> Result<Vec<(Surface, RenderRequest)>, String> {
        let Some(session) = &self.document else {
            return Ok(Vec::new());
        };
        let document = &session.document;
        let page = state.current_page();
        let generation = state.generation();
        let crop = state.slide_crop();
        let target = self
            .surface_targets
            .get(&Surface::Current)
            .copied()
            .or(self.presenter_target)
            .unwrap_or(PixelSize {
                width: 960,
                height: 540,
            });
        let make = |page, crop, target_px, priority| RenderRequest {
            generation,
            page,
            crop,
            target_px,
            priority,
            epoch: 0,
        };
        let mut wanted = Vec::new();
        if let Some(target) = self.audience_target {
            wanted.push((
                Surface::Audience,
                make(state.current_page(), crop, target, RenderPriority::Audience),
            ));
        }
        wanted.push((
            Surface::Current,
            make(page, crop, target, RenderPriority::Presenter),
        ));
        if let Some(next) = document
            .slide_map
            .next_step(page)
            .filter(|next| *next != page)
        {
            wanted.push((
                Surface::Next,
                make(
                    next,
                    crop,
                    self.surface_targets
                        .get(&Surface::Next)
                        .copied()
                        .unwrap_or(target),
                    RenderPriority::Presenter,
                ),
            ));
        }
        if let Some(lookahead) = self.lookahead_page(page) {
            wanted.push((
                Surface::Lookahead,
                make(
                    lookahead,
                    crop,
                    self.surface_targets
                        .get(&Surface::Lookahead)
                        .copied()
                        .or_else(|| self.surface_targets.get(&Surface::Next).copied())
                        .unwrap_or(target),
                    RenderPriority::Presenter,
                ),
            ));
        }
        let notes_target = PixelSize {
            width: ((target.width as f64 * settings.notes_font_scale).round() as u32)
                .clamp(1, 8192),
            height: ((target.height as f64 * settings.notes_font_scale).round() as u32)
                .clamp(1, 8192),
        };
        if let Some(notes_crop) = ferrostage_document::notes_crop(document.layout) {
            wanted.push((
                Surface::Notes(0),
                make(
                    page,
                    notes_crop,
                    self.surface_targets
                        .get(&Surface::Notes(0))
                        .copied()
                        .unwrap_or(notes_target),
                    RenderPriority::Presenter,
                ),
            ));
        }
        for (index, note) in document.notes_pages_for(page).iter().enumerate() {
            wanted.push((
                Surface::Notes(index + 1),
                make(
                    *note,
                    NormalizedRect::FULL,
                    self.surface_targets
                        .get(&Surface::Notes(index + 1))
                        .copied()
                        .unwrap_or(notes_target),
                    RenderPriority::Presenter,
                ),
            ));
        }
        let steps = document.slide_map.steps();
        let position = steps.iter().position(|p| *p == page).unwrap_or(0);
        for neighbour in steps.iter().skip(position.saturating_sub(2)).take(5) {
            wanted.push((
                Surface::Prefetch(neighbour.0),
                make(*neighbour, crop, target, RenderPriority::Prefetch),
            ));
        }
        if self.grid {
            let entries = self
                .page_number_mode
                .entries(&document.slide_map, document.page_count);
            self.grid_start = self.grid_start.min(entries.len().saturating_sub(1));
            for (index, entry) in entries
                .iter()
                .enumerate()
                .skip(self.grid_start)
                .take(settings.grid_visible_pages.min(16) as usize)
                .filter(|(_, entry)| entry.content_number.is_some())
            {
                let p = entry.page;
                wanted.push((
                    Surface::Thumbnail(index),
                    RenderRequest::thumbnail(generation, &session.metadata.pages[p.0], crop, 0)
                        .map_err(|e| e.to_string())?,
                ));
            }
        }
        Ok(wanted)
    }
    pub fn schedule(
        &mut self,
        worker: &RenderHandle,
        state: &PresentationState,
        settings: &ferrostage_settings::PresenterSettings,
    ) -> Result<(), String> {
        let mut wanted = self.requests(state, settings)?;
        wanted.extend(
            self.crop_requests
                .iter()
                .copied()
                .enumerate()
                .map(|(slot, req)| (Surface::CropSample(slot), req)),
        );
        // Promote an exact-pixel Lookahead frame into Next when advancing onto
        // the step that Lookahead already rendered, before retirement drops it.
        if let Some((_, next_req)) = wanted.iter().find(|(s, _)| *s == Surface::Next)
            && !self
                .frame(Surface::Next)
                .is_some_and(|frame| same_pixels(frame.request, *next_req))
            && let Some(promoted) = self
                .frame(Surface::Lookahead)
                .filter(|frame| same_pixels(frame.request, *next_req))
                .cloned()
        {
            self.frames.retain(|(s, _)| *s != Surface::Next);
            self.frames.push((Surface::Next, promoted));
        }
        if self.requested != wanted {
            self.epoch += 1;
            // FIFO worker command ordering cancels stale queued work before
            // replacement jobs. Executing PDFium calls remain non-preemptible.
            let _ack = worker
                .advance_epoch(state.generation(), self.epoch)
                .map_err(|e| e.to_string())?;
            self.pending.clear();
            self.requested = wanted.clone();
        }
        if !wanted.iter().any(|(s, _)| *s == Surface::Lookahead) {
            self.surface_targets.remove(&Surface::Lookahead);
            self.pending
                .retain(|_, (surface, _)| *surface != Surface::Lookahead);
        }
        self.frames.retain(|(surface, frame)| {
            wanted
                .iter()
                .any(|(s, r)| s == surface && same_pixels(*r, frame.request))
        });
        self.failed
            .retain(|request| wanted.iter().any(|(_, r)| same_pixels(*r, *request)));
        for (surface, mut request) in wanted {
            request.epoch = self.epoch;
            if !self
                .frame(surface)
                .is_some_and(|frame| same_pixels(frame.request, request))
            {
                self.request(worker, surface, request)?;
            }
        }
        Ok(())
    }
}

fn same_pixels(a: RenderRequest, b: RenderRequest) -> bool {
    a.generation == b.generation
        && a.page == b.page
        && a.crop == b.crop
        && a.target_px == b.target_px
        && a.priority == b.priority
}

/// Only this exact Audience-priority key may contribute pixels. Old metadata
/// travels with old pixels; safety covers take effect immediately.
pub fn assemble(
    mut desired: AudienceProjectionSnapshot,
    previous: &AudienceProjectionSnapshot,
    frame: Option<&ReadyFrame>,
    target: Option<PixelSize>,
    texture_budget_bytes: usize,
) -> AudienceProjectionSnapshot {
    if desired.stage == AudienceStage::Curtain {
        return desired;
    }
    if let Some(frame) = frame.filter(|f| {
        f.request.generation == desired.generation
            && f.request.page == desired.current_page
            && f.request.crop == desired.slide_crop
            && Some(f.request.target_px) == target
            && f.request.priority == RenderPriority::Audience
    }) {
        desired.visual = Some(AudienceVisual {
            texture_budget_bytes,
            page: frame.frame.clone(),
            media: Vec::new(),
        });
        return desired;
    }
    let mut held = previous.clone();
    held.stage = desired.stage;
    held.blank_mode = desired.blank_mode;
    if let Some(visual) = &mut held.visual {
        visual.texture_budget_bytes = texture_budget_bytes;
    }
    held.laser_pos_norm = None;
    held.strokes = Default::default();
    if previous.visual.is_none() {
        desired.laser_pos_norm = None;
        desired.strokes = Default::default();
        desired
    } else {
        held
    }
}

pub fn request_for(
    generation: DocumentGeneration,
    page: PhysicalPage,
    crop: NormalizedRect,
) -> RenderRequest {
    RenderRequest {
        generation,
        page,
        crop,
        target_px: PixelSize {
            width: 960,
            height: 540,
        },
        priority: RenderPriority::Presenter,
        epoch: 0,
    }
}

#[cfg(test)]
mod tests;

/// Bound the active audience allocation to its share of the configured L1
/// budget. The Presenter uses the other half; image aspect ratio stays intact.
pub fn budgeted_target(target: PixelSize, budget: usize) -> PixelSize {
    let bytes = f64::from(target.width) * f64::from(target.height) * 4.;
    let scale = ((budget as f64 / bytes).sqrt()).min(1.);
    PixelSize {
        width: (f64::from(target.width) * scale).floor().max(1.) as u32,
        height: (f64::from(target.height) * scale).floor().max(1.) as u32,
    }
}
