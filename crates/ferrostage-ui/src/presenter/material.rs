//! OS-native System Backdrop material engine (`style:native-glass`, `ADR-012`).
//!
//! Resolves window backdrop appearance, root fill, and translucent vs. opaque
//! token sets through the deterministic R1 priority chain without `unsafe` code:
//! 1. OS High Contrast -> Solid Fallback (`Opaque`, `alpha == 1.0`)
//! 2. OLED Pure Black (`Theme::Black`) -> Solid Fallback (`#000000`, `alpha == 1.0`)
//! 3. User `Backdrop::Solid` or OS Reduce Transparency -> Solid Fallback
//! 4. Unsupported host OS / Windows `< 22621` / unknown build (`None`) / Linux -> Solid Fallback
//! 5. Valid cross-platform backdrop enum unsupported on this host -> preserve preference + Solid Fallback
//! 6. Windows polarity mismatch (pinned Light/Dark opposite OS appearance) -> Solid Fallback
//! 7. Windows `>= 22621` (`MicaBackdrop` / `MicaAltBackdrop`) or macOS (`Blurred` vibrancy) -> transparent root + Surface Wash
//!
//! L1 panels and L2 floating overlays carry no outer drop shadows or `ground_shadow`
//! child layers; all L2 overlays paint opaque (`alpha == 1.0`) with a 1px border.
use crate::theme::{self, Palette};
use ferrostage_settings::{Backdrop, Theme};
use gpui::{
    Background, Div, Rgba, Window, WindowBackgroundAppearance, div, linear_color_stop,
    linear_gradient, prelude::*, px, rgb,
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HostPlatform {
    Windows,
    MacOs,
    Linux,
}

impl HostPlatform {
    pub(crate) const fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

/// Independent OS accessibility restrictions probed on a 2-second throttle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AccessibilityFlags {
    pub high_contrast: bool,
    pub reduce_transparency: bool,
}

/// Injectable host + accessibility + polarity snapshot used by both the R1
/// material resolver and General settings option filtering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HostPolicy {
    pub platform: HostPlatform,
    pub windows_build: Option<u32>,
    pub system_dark: bool,
    pub high_contrast: bool,
    pub reduce_transparency: bool,
}

impl HostPolicy {
    /// Shared single source of truth for OS-stratified backdrop options.
    /// Both the material engine and General settings consult this method,
    /// delegating Windows eligibility to `ferrostage_platform::windows_build_allows_mica`.
    pub(crate) const fn supported_backdrops(self) -> &'static [Backdrop] {
        match self.platform {
            HostPlatform::Windows => {
                if ferrostage_platform::windows_build_allows_mica(self.windows_build) {
                    &[Backdrop::Mica, Backdrop::MicaAlt, Backdrop::Solid]
                } else {
                    &[]
                }
            }
            HostPlatform::MacOs => &[Backdrop::Vibrancy, Backdrop::Solid],
            HostPlatform::Linux => &[],
        }
    }

    pub(crate) const fn supports_backdrop_picker(self) -> bool {
        !self.supported_backdrops().is_empty()
    }
}

/// Test-only host policy override for deterministic headless GPUI integration tests.
#[cfg(all(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MaterialHostOverride {
    pub platform: HostPlatform,
    pub windows_build: Option<u32>,
    pub high_contrast: bool,
    pub reduce_transparency: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum EffectiveMaterial {
    Mica,
    MicaAlt,
    Vibrancy,
    #[default]
    Solid,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FallbackReason {
    None,
    HighContrast,
    OledPureBlack,
    #[default]
    UserSolid,
    ReduceTransparency,
    UnsupportedHost,
    UnsupportedBackdrop,
    PolarityMismatch,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ResolvedMaterial {
    pub effective: EffectiveMaterial,
    pub reason: FallbackReason,
    pub window_background: WindowBackgroundAppearance,
    pub transparent_root: bool,
    pub opaque_tokens: bool,
}

impl Default for ResolvedMaterial {
    fn default() -> Self {
        Self::solid(FallbackReason::UserSolid)
    }
}

impl ResolvedMaterial {
    const fn solid(reason: FallbackReason) -> Self {
        Self {
            effective: EffectiveMaterial::Solid,
            reason,
            window_background: WindowBackgroundAppearance::Opaque,
            transparent_root: false,
            opaque_tokens: true,
        }
    }

    /// Evaluate the R1 priority chain (first match wins).
    pub(crate) const fn resolve(theme: Theme, requested: Backdrop, policy: HostPolicy) -> Self {
        // Priority 1: System High Contrast unconditionally forces Solid Fallback.
        if policy.high_contrast {
            return Self::solid(FallbackReason::HighContrast);
        }
        // Priority 2: OLED Pure Black unconditionally forces `#000000` Solid Fallback.
        if matches!(theme, Theme::Black) {
            return Self::solid(FallbackReason::OledPureBlack);
        }
        // Priority 3: Explicit user Solid or system Reduce Transparency.
        if matches!(requested, Backdrop::Solid) {
            return Self::solid(FallbackReason::UserSolid);
        }
        if policy.reduce_transparency {
            return Self::solid(FallbackReason::ReduceTransparency);
        }
        // Priority 4: Host OS / build does not support any native backdrop.
        if !policy.supports_backdrop_picker() {
            return Self::solid(FallbackReason::UnsupportedHost);
        }
        // Priority 5: Valid cross-platform backdrop enum not supported on this host.
        match (policy.platform, requested) {
            (HostPlatform::Windows, Backdrop::Mica | Backdrop::MicaAlt) => {
                // Priority 6: Windows polarity mismatch fallback (`ADR-012`, zero-unsafe).
                let polarity_mismatch = matches!(
                    (theme, policy.system_dark),
                    (Theme::Light, true) | (Theme::Dark, false)
                );
                if polarity_mismatch {
                    return Self::solid(FallbackReason::PolarityMismatch);
                }
                // Priority 7 (Windows >= 22621): Native Mica / Mica Alt.
                // Never exposes `WindowBackgroundAppearance::Blurred` on Windows.
                match requested {
                    Backdrop::Mica => Self {
                        effective: EffectiveMaterial::Mica,
                        reason: FallbackReason::None,
                        window_background: WindowBackgroundAppearance::MicaBackdrop,
                        transparent_root: true,
                        opaque_tokens: false,
                    },
                    Backdrop::MicaAlt => Self {
                        effective: EffectiveMaterial::MicaAlt,
                        reason: FallbackReason::None,
                        window_background: WindowBackgroundAppearance::MicaAltBackdrop,
                        transparent_root: true,
                        opaque_tokens: false,
                    },
                    Backdrop::Vibrancy | Backdrop::Solid => {
                        Self::solid(FallbackReason::UnsupportedBackdrop)
                    }
                }
            }
            (HostPlatform::MacOs, Backdrop::Vibrancy) => Self {
                effective: EffectiveMaterial::Vibrancy,
                reason: FallbackReason::None,
                window_background: WindowBackgroundAppearance::Blurred,
                transparent_root: true,
                opaque_tokens: false,
            },
            _ => Self::solid(FallbackReason::UnsupportedBackdrop),
        }
    }

    pub(crate) const fn status_key(self) -> &'static str {
        match (self.effective, self.reason) {
            (EffectiveMaterial::Mica, _) => "settings-backdrop-active-mica",
            (EffectiveMaterial::MicaAlt, _) => "settings-backdrop-active-mica-alt",
            (EffectiveMaterial::Vibrancy, _) => "settings-backdrop-active-vibrancy",
            (EffectiveMaterial::Solid, FallbackReason::HighContrast) => {
                "settings-backdrop-fallback-high-contrast"
            }
            (EffectiveMaterial::Solid, FallbackReason::OledPureBlack) => {
                "settings-backdrop-fallback-oled"
            }
            (EffectiveMaterial::Solid, FallbackReason::ReduceTransparency) => {
                "settings-backdrop-fallback-reduce-transparency"
            }
            (EffectiveMaterial::Solid, FallbackReason::UnsupportedHost) => {
                "settings-backdrop-fallback-unsupported-host"
            }
            (EffectiveMaterial::Solid, FallbackReason::UnsupportedBackdrop) => {
                "settings-backdrop-fallback-unsupported-backdrop"
            }
            (EffectiveMaterial::Solid, FallbackReason::PolarityMismatch) => {
                "settings-backdrop-fallback-polarity-mismatch"
            }
            (EffectiveMaterial::Solid, FallbackReason::UserSolid | FallbackReason::None) => {
                "settings-backdrop-solid-user"
            }
        }
    }
}

#[cfg(all(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MaterialProbe {
    pub effective: EffectiveMaterial,
    pub reason: FallbackReason,
    pub status_key: &'static str,
    pub window_background: WindowBackgroundAppearance,
    pub transparent_root: bool,
    pub root_fill: u32,
    pub palette_is_dark: bool,
    pub palette_is_oled: bool,
    pub palette_is_opaque: bool,
}

#[derive(Default)]
pub(super) struct Material {
    resolved: ResolvedMaterial,
    last_policy: Option<HostPolicy>,
    a11y_cache: Option<(Instant, AccessibilityFlags)>,
    last_applied_appearance: Option<WindowBackgroundAppearance>,
    #[cfg(all(test, feature = "test-support"))]
    last_palette: Option<Palette>,
}

impl Material {
    pub(super) fn update(
        &mut self,
        theme: Theme,
        requested: Backdrop,
        system_dark: bool,
        #[cfg(all(test, feature = "test-support"))] host_override: Option<MaterialHostOverride>,
        window: &Window,
    ) {
        #[cfg(all(test, feature = "test-support"))]
        if let Some(ov) = host_override {
            let policy = HostPolicy {
                platform: ov.platform,
                windows_build: ov.windows_build,
                system_dark,
                high_contrast: ov.high_contrast,
                reduce_transparency: ov.reduce_transparency,
            };
            self.update_with(
                theme,
                requested,
                policy.platform,
                policy.windows_build,
                system_dark,
                || AccessibilityFlags {
                    high_contrast: ov.high_contrast,
                    reduce_transparency: ov.reduce_transparency,
                },
                true,
                |appearance| window.set_background_appearance(appearance),
            );
            return;
        }

        let platform = HostPlatform::current();
        let windows_build = ferrostage_platform::windows_build_number();
        self.update_with(
            theme,
            requested,
            platform,
            windows_build,
            system_dark,
            probe_system_accessibility,
            false,
            |appearance| window.set_background_appearance(appearance),
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn update_with<P, A>(
        &mut self,
        theme: Theme,
        requested: Backdrop,
        platform: HostPlatform,
        windows_build: Option<u32>,
        system_dark: bool,
        mut probe_a11y: P,
        bypass_throttle: bool,
        mut apply_appearance: A,
    ) where
        P: FnMut() -> AccessibilityFlags,
        A: FnMut(WindowBackgroundAppearance),
    {
        // The OS can toggle high contrast or reduced transparency without firing
        // appearance notifications. Bound native probes independently of frame rate.
        let should_probe = bypass_throttle
            || self
                .a11y_cache
                .is_none_or(|(at, _)| at.elapsed() >= Duration::from_secs(2));
        if should_probe {
            self.a11y_cache = Some((Instant::now(), probe_a11y()));
        }
        let flags = self.a11y_cache.map(|(_, flags)| flags).unwrap_or_default();
        let policy = HostPolicy {
            platform,
            windows_build,
            system_dark,
            high_contrast: flags.high_contrast,
            reduce_transparency: flags.reduce_transparency,
        };
        let resolved = ResolvedMaterial::resolve(theme, requested, policy);
        if self.last_applied_appearance != Some(resolved.window_background) {
            apply_appearance(resolved.window_background);
            self.last_applied_appearance = Some(resolved.window_background);
        }
        self.last_policy = Some(policy);
        self.resolved = resolved;
    }

    pub(super) fn status_key(&self) -> &'static str {
        self.resolved.status_key()
    }

    pub(super) fn is_glass(&self) -> bool {
        self.resolved.transparent_root
    }

    pub(super) fn uses_opaque_tokens(&self) -> bool {
        self.resolved.opaque_tokens
    }

    pub(super) fn supported_backdrops(&self) -> &'static [Backdrop] {
        self.last_policy.map_or_else(
            || {
                HostPolicy {
                    platform: HostPlatform::current(),
                    windows_build: ferrostage_platform::windows_build_number(),
                    system_dark: false,
                    high_contrast: false,
                    reduce_transparency: false,
                }
                .supported_backdrops()
            },
            HostPolicy::supported_backdrops,
        )
    }

    pub(super) fn supports_backdrop_picker(&self) -> bool {
        !self.supported_backdrops().is_empty()
    }

    #[cfg(all(test, feature = "test-support"))]
    pub(super) fn record_palette(&mut self, p: Palette) {
        self.last_palette = Some(p);
    }

    #[cfg(all(test, feature = "test-support"))]
    pub(super) fn probe(&self) -> MaterialProbe {
        let p = self.last_palette.unwrap_or(theme::LIGHT_OPAQUE);
        MaterialProbe {
            effective: self.resolved.effective,
            reason: self.resolved.reason,
            status_key: self.resolved.status_key(),
            window_background: self.resolved.window_background,
            transparent_root: self.resolved.transparent_root,
            root_fill: p.window_bg,
            palette_is_dark: p.is_dark,
            palette_is_oled: p.is_oled,
            palette_is_opaque: p.is_opaque,
        }
    }

    /// L0 root backdrop: transparent over an active OS System Backdrop so Mica /
    /// Mica Alt / macOS vibrancy shows through; solid `window_bg` (`#F3F3F3` /
    /// `#202020` / `#000000`) under Solid Fallback or OLED Pure Black.
    pub(super) fn field_backdrop(&self, p: Palette) -> Div {
        let fill: gpui::Fill = if self.resolved.transparent_root {
            gpui::transparent_black().into()
        } else {
            rgb(p.window_bg).into()
        };
        div().absolute().inset_0().bg(fill)
    }

    /// One L1 neutral Surface Wash panel: 8px desktop radius, 1px hairline border,
    /// zero outer drop shadow and zero shadow child layers.
    pub(super) fn panel(&self, p: Palette) -> Div {
        div()
            .rounded(px(theme::PANEL_RADIUS))
            .bg(p.sheet.color())
            .border_1()
            .border_color(p.sheet_edge.color())
    }

    /// L2 floating overlay (menus, popovers, page browser, tooltips, notices):
    /// always opaque (`alpha == 1.0`), 1px border, empty `box_shadow`, zero shadow child.
    pub(super) fn floating(&self, p: Palette) -> Div {
        floating_surface(p)
    }

    pub(super) fn well_bg(&self, p: Palette) -> Rgba {
        well_bg_for(p, self.is_glass())
    }

    pub(super) fn control_bg(&self, p: Palette) -> Rgba {
        p.control.resolve(p.sheet_solid, self.is_glass()).color()
    }

    pub(super) fn control_hover_bg(&self, p: Palette) -> Rgba {
        p.control_hover
            .resolve(p.sheet_solid, self.is_glass())
            .color()
    }

    pub(super) fn control_pressed_bg(&self, p: Palette) -> Rgba {
        p.control_pressed
            .resolve(p.sheet_solid, self.is_glass())
            .color()
    }

    pub(super) fn control_edge_color(&self, p: Palette) -> Rgba {
        p.control_edge.resolve(p.window_bg, self.is_glass()).color()
    }

    pub(super) fn hairline_color(&self, p: Palette) -> Rgba {
        p.hairline.resolve(p.window_bg, self.is_glass()).color()
    }

    /// Shallow highlight on the shared header timer readout.
    pub(super) fn readout(&self, p: Palette) -> Background {
        let (top, base) = if self.is_glass() {
            (theme::READOUT_TOP_ALPHA, theme::READOUT_BASE_ALPHA)
        } else {
            (1., 1.)
        };
        linear_gradient(
            180.,
            linear_color_stop(rgb(p.raised).alpha(top), 0.),
            linear_color_stop(rgb(p.sheet_solid).alpha(base), 1.),
        )
    }

    /// A status line on its own panel, led by a status-colored mark so the meaning
    /// never depends on the text color alone.
    pub(super) fn notice(&self, p: Palette, mark: u32) -> Div {
        self.panel(p)
            .flex_shrink_0()
            .min_h(px(theme::CONTROL))
            .px(px(theme::SPACE_MD))
            .py(px(theme::SPACE_XS))
            .flex()
            .items_center()
            .gap(px(theme::SPACE_SM))
            .child(
                div()
                    .size(px(8.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(rgb(mark)),
            )
    }

    #[cfg(test)]
    fn expire_policy_for_test(&mut self) {
        if let Some((_, flags)) = self.a11y_cache {
            self.a11y_cache = Some((Instant::now() - Duration::from_secs(3), flags));
        }
    }
}

pub(super) fn well_bg_for(p: Palette, glass: bool) -> Rgba {
    p.well.resolve(p.sheet_solid, glass).color()
}

/// Shared L2 floating overlay builder: strictly opaque (`alpha == 1.0`), 1px border,
/// zero `box_shadow`, and zero shadow child elements (eliminates dark-Mica halos).
pub(super) fn floating_surface(p: Palette) -> Div {
    div()
        .rounded(px(theme::PANEL_RADIUS))
        .bg(rgb(p.overlay_solid))
        .border_1()
        .border_color(p.overlay_edge.color())
}

#[cfg(target_os = "windows")]
fn probe_system_accessibility() -> AccessibilityFlags {
    use windows::UI::ViewManagement::{AccessibilitySettings, UISettings};
    let reduce_transparency = UISettings::new()
        .and_then(|settings| settings.AdvancedEffectsEnabled())
        .map(|enabled| !enabled)
        .unwrap_or(false);
    let high_contrast = AccessibilitySettings::new()
        .and_then(|settings| settings.HighContrast())
        .unwrap_or(false);
    AccessibilityFlags {
        high_contrast,
        reduce_transparency,
    }
}

#[cfg(target_os = "macos")]
fn probe_system_accessibility() -> AccessibilityFlags {
    let workspace = objc2_app_kit::NSWorkspace::sharedWorkspace();
    AccessibilityFlags {
        high_contrast: workspace.accessibilityDisplayShouldIncreaseContrast(),
        reduce_transparency: workspace.accessibilityDisplayShouldReduceTransparency(),
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn probe_system_accessibility() -> AccessibilityFlags {
    AccessibilityFlags::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{ALL_PALETTES, DARK, LIGHT, OLED};
    use gpui::Styled;

    fn win11_policy(system_dark: bool) -> HostPolicy {
        HostPolicy {
            platform: HostPlatform::Windows,
            windows_build: Some(22_621),
            system_dark,
            high_contrast: false,
            reduce_transparency: false,
        }
    }

    #[test]
    fn r1_priority_chain_covers_all_os_accessibility_oled_and_polarity_paths() {
        // 1. High contrast overrides everything (even OLED / Mica).
        let hc = HostPolicy {
            high_contrast: true,
            ..win11_policy(false)
        };
        let res = ResolvedMaterial::resolve(Theme::Black, Backdrop::Mica, hc);
        assert_eq!(res.effective, EffectiveMaterial::Solid);
        assert_eq!(res.reason, FallbackReason::HighContrast);
        assert_eq!(res.window_background, WindowBackgroundAppearance::Opaque);
        assert!(!res.transparent_root && res.opaque_tokens);

        // 2. OLED Pure Black unconditionally forces Solid regardless of Mica/Vibrancy.
        let oled = ResolvedMaterial::resolve(Theme::Black, Backdrop::Mica, win11_policy(true));
        assert_eq!(oled.effective, EffectiveMaterial::Solid);
        assert_eq!(oled.reason, FallbackReason::OledPureBlack);
        assert_eq!(oled.window_background, WindowBackgroundAppearance::Opaque);
        assert!(!oled.transparent_root && oled.opaque_tokens);

        // 3a. User explicitly chooses Solid.
        let solid = ResolvedMaterial::resolve(Theme::Light, Backdrop::Solid, win11_policy(false));
        assert_eq!(solid.effective, EffectiveMaterial::Solid);
        assert_eq!(solid.reason, FallbackReason::UserSolid);

        // 3b. Independent OS Reduce Transparency forces Solid.
        let rt = HostPolicy {
            reduce_transparency: true,
            ..win11_policy(false)
        };
        let reduced = ResolvedMaterial::resolve(Theme::Light, Backdrop::Mica, rt);
        assert_eq!(reduced.effective, EffectiveMaterial::Solid);
        assert_eq!(reduced.reason, FallbackReason::ReduceTransparency);

        // 4. Windows < 22621 (Win10 19045, Win11 21H2 22000/22620, None) and Linux -> UnsupportedHost.
        for bad_build in [Some(18_362), Some(19_045), Some(22_000), Some(22_620), None] {
            let p = HostPolicy {
                windows_build: bad_build,
                ..win11_policy(false)
            };
            assert!(
                !p.supports_backdrop_picker(),
                "build {bad_build:?} must hide picker"
            );
            let r = ResolvedMaterial::resolve(Theme::System, Backdrop::Mica, p);
            assert_eq!(r.effective, EffectiveMaterial::Solid);
            assert_eq!(r.reason, FallbackReason::UnsupportedHost);
            assert_eq!(r.window_background, WindowBackgroundAppearance::Opaque);
        }
        let linux = HostPolicy {
            platform: HostPlatform::Linux,
            windows_build: None,
            system_dark: true,
            high_contrast: false,
            reduce_transparency: false,
        };
        assert!(!linux.supports_backdrop_picker());
        let r_linux = ResolvedMaterial::resolve(Theme::System, Backdrop::Mica, linux);
        assert_eq!(r_linux.reason, FallbackReason::UnsupportedHost);

        // 5. Cross-platform valid enum unsupported on current host (e.g. Vibrancy on Win11, Mica on macOS).
        let win_vib =
            ResolvedMaterial::resolve(Theme::System, Backdrop::Vibrancy, win11_policy(false));
        assert_eq!(win_vib.effective, EffectiveMaterial::Solid);
        assert_eq!(win_vib.reason, FallbackReason::UnsupportedBackdrop);

        let mac = HostPolicy {
            platform: HostPlatform::MacOs,
            windows_build: None,
            system_dark: false,
            high_contrast: false,
            reduce_transparency: false,
        };
        assert_eq!(
            mac.supported_backdrops(),
            &[Backdrop::Vibrancy, Backdrop::Solid]
        );
        let mac_mica = ResolvedMaterial::resolve(Theme::System, Backdrop::Mica, mac);
        assert_eq!(mac_mica.effective, EffectiveMaterial::Solid);
        assert_eq!(mac_mica.reason, FallbackReason::UnsupportedBackdrop);
        let mac_vib = ResolvedMaterial::resolve(Theme::Dark, Backdrop::Vibrancy, mac);
        assert_eq!(mac_vib.effective, EffectiveMaterial::Vibrancy);
        assert_eq!(
            mac_vib.window_background,
            WindowBackgroundAppearance::Blurred
        );
        assert!(mac_vib.transparent_root && !mac_vib.opaque_tokens);

        // 6. Windows Polarity Mismatch Fallback (zero-unsafe ADR-012).
        let light_on_dark =
            ResolvedMaterial::resolve(Theme::Light, Backdrop::Mica, win11_policy(true));
        assert_eq!(light_on_dark.effective, EffectiveMaterial::Solid);
        assert_eq!(light_on_dark.reason, FallbackReason::PolarityMismatch);
        assert_eq!(
            light_on_dark.window_background,
            WindowBackgroundAppearance::Opaque
        );

        let dark_on_light =
            ResolvedMaterial::resolve(Theme::Dark, Backdrop::MicaAlt, win11_policy(false));
        assert_eq!(dark_on_light.effective, EffectiveMaterial::Solid);
        assert_eq!(dark_on_light.reason, FallbackReason::PolarityMismatch);

        // 7. Matching polarity on Windows 11 >= 22621 activates Mica / Mica Alt (never Blurred).
        assert_eq!(
            win11_policy(false).supported_backdrops(),
            &[Backdrop::Mica, Backdrop::MicaAlt, Backdrop::Solid]
        );
        let mica_light =
            ResolvedMaterial::resolve(Theme::Light, Backdrop::Mica, win11_policy(false));
        assert_eq!(mica_light.effective, EffectiveMaterial::Mica);
        assert_eq!(mica_light.reason, FallbackReason::None);
        assert_eq!(
            mica_light.window_background,
            WindowBackgroundAppearance::MicaBackdrop
        );
        assert!(mica_light.transparent_root && !mica_light.opaque_tokens);

        let mica_alt_dark =
            ResolvedMaterial::resolve(Theme::Dark, Backdrop::MicaAlt, win11_policy(true));
        assert_eq!(mica_alt_dark.effective, EffectiveMaterial::MicaAlt);
        assert_eq!(
            mica_alt_dark.window_background,
            WindowBackgroundAppearance::MicaAltBackdrop
        );

        let mica_system =
            ResolvedMaterial::resolve(Theme::System, Backdrop::Mica, win11_policy(true));
        assert_eq!(mica_system.effective, EffectiveMaterial::Mica);
    }

    #[test]
    fn material_throttles_probes_switches_mica_to_solid_and_recovers_after_a11y_clears() {
        let mut material = Material::default();
        let mut probe_calls = 0usize;
        let mut appearances = Vec::new();
        let mut flags = AccessibilityFlags::default();

        // First Mica update probes once and applies MicaBackdrop.
        material.update_with(
            Theme::System,
            Backdrop::Mica,
            HostPlatform::Windows,
            Some(22_621),
            false,
            || {
                probe_calls += 1;
                flags
            },
            false,
            |appearance| appearances.push(appearance),
        );
        assert!(material.is_glass());
        assert!(!material.uses_opaque_tokens());
        assert_eq!(material.status_key(), "settings-backdrop-active-mica");
        assert_eq!(probe_calls, 1);
        assert_eq!(appearances, vec![WindowBackgroundAppearance::MicaBackdrop]);

        // Repeat within 2s stays throttled and emits no duplicate appearance write.
        material.update_with(
            Theme::System,
            Backdrop::Mica,
            HostPlatform::Windows,
            Some(22_621),
            false,
            || {
                probe_calls += 1;
                flags
            },
            false,
            |appearance| appearances.push(appearance),
        );
        assert_eq!(probe_calls, 1);
        assert_eq!(appearances.len(), 1);

        // Runtime switch Mica -> Solid flips to Opaque + solid root + opaque tokens immediately.
        material.update_with(
            Theme::System,
            Backdrop::Solid,
            HostPlatform::Windows,
            Some(22_621),
            false,
            || {
                probe_calls += 1;
                flags
            },
            false,
            |appearance| appearances.push(appearance),
        );
        assert!(!material.is_glass());
        assert!(material.uses_opaque_tokens());
        assert_eq!(material.status_key(), "settings-backdrop-solid-user");
        assert_eq!(
            appearances,
            vec![
                WindowBackgroundAppearance::MicaBackdrop,
                WindowBackgroundAppearance::Opaque,
            ]
        );

        // Switch to MicaAlt -> applies MicaAltBackdrop.
        material.update_with(
            Theme::System,
            Backdrop::MicaAlt,
            HostPlatform::Windows,
            Some(22_621),
            false,
            || flags,
            false,
            |appearance| appearances.push(appearance),
        );
        assert!(material.is_glass());
        assert_eq!(material.status_key(), "settings-backdrop-active-mica-alt");
        assert_eq!(
            appearances.last(),
            Some(&WindowBackgroundAppearance::MicaAltBackdrop)
        );

        // Expire throttle + enable Reduce Transparency -> falls back to Solid, then clears -> recovers.
        material.expire_policy_for_test();
        flags.reduce_transparency = true;
        material.update_with(
            Theme::System,
            Backdrop::MicaAlt,
            HostPlatform::Windows,
            Some(22_621),
            false,
            || flags,
            false,
            |appearance| appearances.push(appearance),
        );
        assert!(!material.is_glass());
        assert_eq!(
            material.status_key(),
            "settings-backdrop-fallback-reduce-transparency"
        );

        material.expire_policy_for_test();
        flags.reduce_transparency = false;
        material.update_with(
            Theme::System,
            Backdrop::MicaAlt,
            HostPlatform::Windows,
            Some(22_621),
            false,
            || flags,
            false,
            |appearance| appearances.push(appearance),
        );
        assert!(material.is_glass());
        assert_eq!(material.status_key(), "settings-backdrop-active-mica-alt");
    }

    #[test]
    fn l1_panels_and_l2_overlays_have_zero_shadows_and_l2_is_strictly_opaque() {
        let mut material = Material::default();
        for use_glass in [true, false] {
            let requested = if use_glass {
                Backdrop::Mica
            } else {
                Backdrop::Solid
            };
            material.update_with(
                Theme::System,
                requested,
                HostPlatform::Windows,
                Some(22_621),
                false,
                AccessibilityFlags::default,
                true,
                |_| {},
            );
            assert_eq!(material.is_glass(), use_glass);

            for (name, p) in ALL_PALETTES {
                let mut panel = material.panel(p);
                assert!(
                    panel
                        .style()
                        .box_shadow
                        .as_deref()
                        .unwrap_or(&[])
                        .is_empty(),
                    "{name} L1 panel must have no box_shadow"
                );
                assert_eq!(
                    panel.style().border_color,
                    Some(p.sheet_edge.color().into()),
                    "{name} L1 panel keeps 1px border"
                );

                let mut floating = material.floating(p);
                assert!(
                    floating
                        .style()
                        .box_shadow
                        .as_deref()
                        .unwrap_or(&[])
                        .is_empty(),
                    "{name} L2 floating overlay must have no outer box_shadow"
                );
                assert_eq!(
                    floating.style().border_color,
                    Some(p.overlay_edge.color().into()),
                    "{name} L2 floating overlay must keep 1px border"
                );
                assert_eq!(
                    floating.style().background,
                    Some(gpui::Fill::from(rgb(p.overlay_solid))),
                    "{name} L2 floating overlay must paint opaque alpha == 1.0"
                );
                assert_eq!(p.overlay.alpha, 1.0, "{name} overlay tint alpha == 1.0");
            }
        }

        // Root backdrop is transparent when glass is active, solid window_bg when opaque/OLED.
        material.update_with(
            Theme::System,
            Backdrop::Mica,
            HostPlatform::Windows,
            Some(22_621),
            false,
            AccessibilityFlags::default,
            true,
            |_| {},
        );
        let mut glass_root = material.field_backdrop(LIGHT);
        assert_eq!(
            glass_root.style().background,
            Some(gpui::Fill::from(gpui::transparent_black()))
        );

        material.update_with(
            Theme::Black,
            Backdrop::Mica,
            HostPlatform::Windows,
            Some(22_621),
            true,
            AccessibilityFlags::default,
            true,
            |_| {},
        );
        let mut oled_root = material.field_backdrop(OLED);
        assert_eq!(
            oled_root.style().background,
            Some(gpui::Fill::from(rgb(0x000000)))
        );

        let mut dark_solid_root = material.field_backdrop(DARK.opaque());
        assert_eq!(
            dark_solid_root.style().background,
            Some(gpui::Fill::from(rgb(DARK.window_bg)))
        );
    }
}
