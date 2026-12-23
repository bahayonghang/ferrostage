# ADR-012: Adopt OS-native desktop glass (`style:native-glass`) with zero-`unsafe` polarity fallback

Status: accepted (2026-12-23)

## Decision

FerroStage migrates its Presenter Window material from synthesized `style:airy-glass` radial blobs over an `Opaque` window to Design Atlas `style:native-glass` (`terracotta` colourway) backed by OS-owned System Backdrops: Windows 11 (`build >= 22621`) uses GPUI's native `MicaBackdrop` and `MicaAltBackdrop`, macOS uses native vibrancy (`Blurred`), and Windows 10 (`build < 22621`), Linux, OLED Pure Black (`Theme::Black`), High Contrast, and Reduce Transparency resolve unconditionally to pre-composited opaque Solid Fallback (`alpha == 1.0`). Because the workspace enforces `unsafe_code = "forbid"` and pinned `gpui_windows` (`zed@v1.23.3`) writes `DWMWA_USE_IMMERSIVE_DARK_MODE` from OS appearance rather than an app-pinned theme, FerroStage applies a Polarity Mismatch Fallback on Windows whenever the user pins a Light or Dark theme opposite the OS polarity, instead of adding `unsafe` DWM FFI or forking `gpui_windows`.

## Considered Options

- **Keep synthesized `style:airy-glass` on `Opaque` windows**: rejected because GPUI lacks element-level `backdrop-filter`, leaving dark mode as low-contrast brown flat overlays that compete visually with bright and saturated presentation slides, while `DESIGN.md` drifted past contract validation limits.
- **Expose Windows `WindowBackgroundAppearance::Blurred` as Acrylic**: rejected because pinned `gpui_windows` routes `Blurred` to legacy undocumented `SetWindowCompositionAttribute` (`ACCENT_ENABLE_ACRYLICBLURBEHIND`) rather than DWM `DWMSBT_TRANSIENTWINDOW`, reintroducing Windows 10 drag lag and rounded-corner restoration issues.
- **Add opt-in external DirectComposition HyperGlass or `unsafe` `DwmSetWindowAttribute` wrappers**: rejected because workspace `unsafe_code = "forbid"` prohibits ad-hoc Win32/COM/DXGI `unsafe` in application crates, external DirectComposition mounting remains unverified on upstream GPUI, and presenter reliability outranks custom refractive shaders.

## Consequences

- Settings Schema v1 adds `general.backdrop` (`mica` / `mica_alt` / `vibrancy` / `solid`, stratified and filtered honestly per OS in UI) and `Theme::Black` (OLED Pure Black), while preserving read-only compatibility mapping from legacy `general.glass_effect` so existing configuration files upgrade cleanly.
- Windows native backdrop eligibility is gated at `CurrentBuildNumber >= 22621` (not `22000`) through the existing safe registry reader in `ferrostage-platform`.
- Menus, dropdowns, tooltips, and popovers always paint opaque (`alpha == 1.0`) with a `1px` border and no outer drop shadow to eliminate dark-Mica halo artifacts.
- When a Windows user pins Light mode on a Dark OS (or Dark mode on a Light OS), the presenter transparently falls back to Solid Fallback tokens and discloses the reason in General settings, guaranteeing contrast without violating `unsafe_code = "forbid"` or patching `gpui_windows`.
- Audience projection remains strictly isolated: it never reads `DESIGN.md` tokens, backdrop settings, or presenter surfaces.
