//! Embedded bilingual application catalogs for live UI localization.
use std::{collections::BTreeMap, sync::LazyLock};

static EN: LazyLock<BTreeMap<String, String>> =
    LazyLock::new(|| catalog(include_str!("../../../assets/locales/en-US/app.toml")));
static ZH: LazyLock<BTreeMap<String, String>> =
    LazyLock::new(|| catalog(include_str!("../../../assets/locales/zh-CN/app.toml")));

fn catalog(source: &str) -> BTreeMap<String, String> {
    // These immutable embedded inputs are validated by the catalog contract test.
    toml::from_str(source).expect("valid embedded application locale")
}

#[derive(Clone, Copy)]
pub struct Locale(&'static BTreeMap<String, String>);
impl PartialEq for Locale {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}
impl Eq for Locale {}
impl Locale {
    pub fn new(language: &str) -> Self {
        Self(if language == "en-US" { &EN } else { &ZH })
    }
    pub fn text(self, key: &str) -> &'static str {
        self.0
            .get(key)
            .map(String::as_str)
            .expect("application locale key exists")
    }
    pub fn format(self, key: &str, values: &[(&str, String)]) -> String {
        let mut text = self.text(key).to_string();
        for (name, value) in values {
            text = text.replace(&format!("{{{name}}}"), value);
        }
        text
    }
    pub fn error(self, key: &str, error: impl std::fmt::Display) -> String {
        self.format(key, &[("error", error.to_string())])
    }
    pub fn monitor_error(self, error: &ferrostage_platform::PlatformError) -> String {
        use ferrostage_platform::PlatformError;
        let key = match error {
            PlatformError::UnsupportedPlatform => "monitor-unsupported",
            PlatformError::NativeEnumeration { code, .. } => {
                return self.format("monitor-native-error", &[("code", code.to_string())]);
            }
            PlatformError::IncompleteTopology { .. } => "monitor-incomplete",
            PlatformError::TopologyChanging { .. } => "monitor-changing",
            PlatformError::AmbiguousConnection { .. } => "monitor-ambiguous",
            PlatformError::InvalidGeometry { .. } => "monitor-invalid-geometry",
            PlatformError::WatcherStart { .. } => "monitor-watcher-start",
            PlatformError::WatcherPanicked => "monitor-watcher-panicked",
        };
        self.text(key).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fields(value: &str) -> Vec<&str> {
        let mut result = value
            .split('{')
            .skip(1)
            .filter_map(|part| part.split('}').next())
            .collect::<Vec<_>>();
        result.sort();
        result
    }
    #[test]
    fn monitor_failures_are_localized_without_raw_diagnostics() {
        use ferrostage_platform::PlatformError;
        let failures = [
            (PlatformError::UnsupportedPlatform, "monitor-unsupported"),
            (
                PlatformError::IncompleteTopology {
                    devices: vec!["private-device-path".into()],
                    geometry: Vec::new(),
                },
                "monitor-incomplete",
            ),
            (
                PlatformError::TopologyChanging {
                    before: vec!["private-device-path".into()],
                    after: Vec::new(),
                },
                "monitor-changing",
            ),
            (
                PlatformError::AmbiguousConnection {
                    connection: "private-device-path".into(),
                },
                "monitor-ambiguous",
            ),
            (
                PlatformError::InvalidGeometry {
                    connection: "private-device-path".into(),
                },
                "monitor-invalid-geometry",
            ),
            (
                PlatformError::WatcherStart {
                    message: "private-device-path".into(),
                },
                "monitor-watcher-start",
            ),
            (PlatformError::WatcherPanicked, "monitor-watcher-panicked"),
        ];
        for language in ["zh-CN", "en-US"] {
            let locale = Locale::new(language);
            for (error, key) in &failures {
                let message = locale.monitor_error(error);
                assert_eq!(message, locale.text(key));
                assert!(!message.contains("private-device-path"));
                assert_ne!(message, error.to_string());
            }
            let message = locale.monitor_error(&PlatformError::NativeEnumeration {
                operation: "private-device-path",
                code: 5,
            });
            assert!(message.contains('5'));
            assert!(!message.contains("{code}") && !message.contains("private-device-path"));
            for key in [
                "displays-recovery-wait",
                "displays-recovery-windows",
                "displays-recovery-apply",
            ] {
                assert!(!locale.text(key).is_empty());
            }
            assert!(locale.text("displays-recovery-windows").contains("Win + P"));
            assert!(locale.text("displays-recovery-apply").contains("PDF"));
        }
        assert!(
            Locale::new("zh-CN")
                .text("displays-recovery-windows")
                .contains("设置 > 系统 > 屏幕（显示）> 多显示器")
        );
        assert!(
            Locale::new("zh-CN")
                .text("displays-recovery-apply")
                .contains("应用")
        );
    }

    #[test]
    fn catalogs_have_identical_keys_and_interpolation_fields() {
        assert_eq!(EN.keys().collect::<Vec<_>>(), ZH.keys().collect::<Vec<_>>());
        for (key, value) in EN.iter() {
            assert!(!value.is_empty());
            assert!(!ZH[key].is_empty());
            assert_eq!(fields(value), fields(&ZH[key]), "{key}");
        }
        assert_eq!(Locale::new("en-US").text("start"), "Start presentation");
        assert_eq!(Locale::new("zh-CN").text("start"), "开始演示");
        assert_eq!(
            Locale::new("en-US").format("disabled-label", &[("label", "Open PDF".into())]),
            "Open PDF (unavailable)"
        );
    }

    #[test]
    fn native_backdrop_status_notices_are_localized() {
        for obsolete in [
            "settings-field-general-glass_effect",
            "settings-glass-airy",
            "settings-glass-disabled",
            "settings-glass-system",
            "settings-glass-native",
            "settings-glass-narrow",
            "settings-glass-unavailable",
            "settings-glass-win10",
        ] {
            assert!(!EN.contains_key(obsolete), "obsolete en-US key: {obsolete}");
            assert!(!ZH.contains_key(obsolete), "obsolete zh-CN key: {obsolete}");
        }

        let zh = Locale::new("zh-CN");
        let en = Locale::new("en-US");
        for key in [
            "settings-field-general-backdrop",
            "settings-choice-black",
            "settings-choice-mica",
            "settings-choice-mica_alt",
            "settings-choice-vibrancy",
            "settings-choice-solid",
            "settings-backdrop-active-mica",
            "settings-backdrop-active-mica-alt",
            "settings-backdrop-active-vibrancy",
            "settings-backdrop-solid-user",
            "settings-backdrop-fallback-high-contrast",
            "settings-backdrop-fallback-reduce-transparency",
            "settings-backdrop-fallback-oled",
            "settings-backdrop-fallback-unsupported-host",
            "settings-backdrop-fallback-unsupported-backdrop",
            "settings-backdrop-fallback-polarity-mismatch",
        ] {
            assert!(!zh.text(key).is_empty(), "zh-CN missing {key}");
            assert!(!en.text(key).is_empty(), "en-US missing {key}");
        }
    }

    #[test]
    fn language_restart_notice_removed_and_english_font_preview_leads_with_english() {
        assert!(!EN.contains_key("settings-language-restart"));
        assert!(!ZH.contains_key("settings-language-restart"));
        let en_preview = Locale::new("en-US").text("settings-font-preview");
        assert!(en_preview.starts_with("Presentation ready"));
        assert!(en_preview.contains("演示就绪"));
        assert_eq!(
            Locale::new("zh-CN").text("settings-font-preview"),
            "演示准备就绪 · FerroStage 123 Aa"
        );
        assert!(
            !Locale::new("en-US")
                .text("settings-restart-help")
                .is_empty()
        );
        assert!(
            !Locale::new("zh-CN")
                .text("settings-restart-help")
                .is_empty()
        );
        for lang in ["zh-CN", "en-US"] {
            let l = Locale::new(lang);
            for key in [
                "wb-aux-directory",
                "wb-aux-lookahead",
                "wb-aux-mode-directory",
                "wb-aux-mode-lookahead",
                "wb-aux-mode-label",
            ] {
                assert!(!l.text(key).is_empty(), "{lang} missing {key}");
            }
        }
    }

    #[test]
    fn home_preparation_start_mode_labels_are_localized_and_middot_free() {
        for language in ["zh-CN", "en-US"] {
            let locale = Locale::new(language);
            for key in [
                "home-configured-target",
                "home-start-mode",
                "home-start-mode-dual",
                "home-start-mode-dual-notes",
                "home-start-mode-single",
            ] {
                let text = locale.text(key);
                assert!(!text.is_empty(), "{language} missing {key}");
                assert!(
                    !text.contains('·'),
                    "{language} {key} must not contain template middot: {text}"
                );
            }
        }
    }
}
