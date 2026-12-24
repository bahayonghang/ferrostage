use gpui::{Bounds, IntoElement, Pixels, Styled as _, Window, px};
use std::{cell::Cell, rc::Rc};

/// Minimal scroll-into-view tracker for an element inside a `ScrollHandle` container.
///
/// Unlike `gpui::ScrollAnchor::scroll_to` (which unconditionally snaps the element to
/// the top edge of the viewport), `scroll_into_view` leaves already-visible elements
/// stationary and scrolls only the minimum vertical distance needed when an element
/// extends above or below the viewport.
#[derive(Clone)]
pub(super) struct ScrollReveal {
    handle: gpui::ScrollHandle,
    unscrolled_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl ScrollReveal {
    pub(super) fn for_handle(handle: gpui::ScrollHandle) -> Self {
        Self {
            handle,
            unscrolled_bounds: Rc::new(Cell::new(None)),
        }
    }

    /// Overlay canvas that captures the owning element's unscrolled bounds during
    /// `prepaint`. The owning element should be positioned (`relative()`).
    pub(super) fn measure(&self) -> impl IntoElement {
        let handle = self.handle.clone();
        let slot = self.unscrolled_bounds.clone();
        gpui::canvas(
            move |bounds, _window, _cx| {
                let offset = handle.offset();
                slot.set(Some(Bounds {
                    origin: bounds.origin - offset,
                    size: bounds.size,
                }));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }

    /// Schedules a minimal vertical scroll on the next frame so the element fits
    /// within its scroll container's viewport. Already-visible elements do not move.
    pub(super) fn scroll_into_view(&self, window: &mut Window, _cx: &mut gpui::App) {
        let this = self.clone();
        window.on_next_frame(move |_, _| {
            let Some(item) = this.unscrolled_bounds.get() else {
                return;
            };
            let viewport = this.handle.bounds();
            if viewport.size.height <= px(0.) {
                return;
            }
            let offset = this.handle.offset();
            let visible_top = item.top() + offset.y;
            let visible_bottom = item.bottom() + offset.y;
            let next_y = if item.size.height > viewport.size.height || visible_top < viewport.top()
            {
                viewport.top() - item.top()
            } else if visible_bottom > viewport.bottom() {
                viewport.bottom() - item.bottom()
            } else {
                return;
            };
            let max_offset = this.handle.max_offset();
            let clamped_y = next_y.clamp(-max_offset.y, px(0.));
            if (clamped_y - offset.y).abs() > px(0.5) {
                this.handle.set_offset(gpui::point(offset.x, clamped_y));
            }
        });
    }
}
