# FerroStage

FerroStage is a dual-window PDF and Beamer presentation stage that separates the private presenter workspace from the public audience projection.

## Window Roles & Material

**Presenter Window**:
The private operator window hosting Idle Home, Settings, Displays, and the Presenter Workbench.
_Avoid_: Control screen, host view, main UI

**Audience Window**:
The public projection window that exists only during Presenting and renders strictly from `AudienceProjectionSnapshot` without speaker notes or presenter theme chrome.
_Avoid_: Projector screen, secondary display window

**Integrated Titlebar**:
The platform-adapted transparent window strip painted over the presenter backdrop with drag and native caption controls.
_Avoid_: Custom header bar, top strip

**System Backdrop**:
An operating-system-owned translucent window material (`Mica`, `Mica Alt` on Windows 11 `build >= 22621`; vibrancy on macOS) behind the Presenter Window.
_Avoid_: Window blur hack, fake glass, wallpaper overlay

**Surface Wash**:
A neutral translucent tint layered over the active System Backdrop to separate chrome strips, scrollable canvases, tiles, and cards while maintaining readable contrast.
_Avoid_: Glass tint, panel opacity

**Solid Fallback**:
An opaque (`alpha == 1.0`) pre-composited presenter surface set used when translucency is disabled, unsupported by the host OS, overridden by accessibility or OLED Pure Black, or blocked by polarity mismatch.
_Avoid_: Flat mode, no-blur theme

**Polarity Mismatch Fallback**:
The automatic switch to Solid Fallback when the user pins a Light or Dark presenter theme whose polarity opposes the host Windows system appearance.
_Avoid_: Theme bug, dark mode override

## Presenter Workbench & Notes-Free Layout

**Start Mode**:
The presentation launch configuration selecting dual-screen standard (`Dual`), dual-screen notes-first (`DualNotes`), or single-screen playback (`Single`).
_Avoid_: Display mode, projection mode

**Previews Layout**:
The notes-free Presenter Workbench composition activated automatically when the loaded PDF has neither same-page notes crops nor independent notes pages.
_Avoid_: Empty notes view, two-column fallback

**Auxiliary Pane**:
The adaptive secondary region beneath the aspect-fitted Next slide card in Previews Layout, displaying either the Chapter Directory or the Lookahead Preview according to document metadata.
_Avoid_: Right sidebar, notes placeholder, filler widget

**Lookahead Preview**:
The read-only preview of the slide two content steps ahead (`+2`) shown in the Auxiliary Pane when navigating a notes-free document.
_Avoid_: Third slide, mini thumbnail

**Chapter Directory**:
The presenter-only depth 1–2 outline mapped from PDF bookmarks onto navigable content steps, highlighting the current section without exposing notes targets to the Audience Window.
_Avoid_: TOC, bookmark tree
