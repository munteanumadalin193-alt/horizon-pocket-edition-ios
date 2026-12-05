//! Raised-style HUD settings for Horizon PE. Rendering uses the branch's engine bridge.
use mod_api::{Hooks, Registrar, RegistrationContext, SettingSpec};

const LAYERS: &[(&str, &str, f64)] = &[
    ("hotbar", "Hotbar", 2.0),
    ("player_health", "Health / armor / hunger / air", 2.0),
    ("vehicle_health", "Mount health", 2.0),
    ("contextual_info_bar", "Experience / locator / jump bar", 2.0),
    ("selected_item_name", "Held item name", 2.0),
    ("effects", "Status effects", 0.0),
    ("chat", "Chat", 0.0),
    ("scoreboard_sidebar", "Scoreboard", 0.0),
    ("boss_overlay", "Boss bar", 0.0),
    ("crosshair", "Crosshair", 0.0),
    ("title", "Titles", 0.0),
    ("overlay_message", "Action bar", 0.0),
    ("subtitle_overlay", "Subtitles", 0.0),
    ("tab_list", "Player list", 0.0),
];

#[derive(Default)]
struct Raised;

#[mod_api::horizon_mod]
impl Hooks for Raised {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for &(id, label, lift) in LAYERS {
            registrar.register_setting(SettingSpec::range(
                format!("{id}_x"), format!("{label}: X offset"), -200.0, 200.0, 1.0, 0.0,
            )).expect("valid Raised X setting");
            registrar.register_setting(SettingSpec::range(
                format!("{id}_y"), format!("{label}: upward offset"), -200.0, 200.0, 1.0, lift,
            )).expect("valid Raised Y setting");
        }
        registrar.register_setting(SettingSpec::toggle(
            "selection_fix", "Repair hotbar selection indicator", true,
        )).expect("valid Raised selection setting");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_raise_bottom_stack_only() {
        assert_eq!(LAYERS.iter().find(|l| l.0 == "hotbar").unwrap().2, 2.0);
        assert_eq!(LAYERS.iter().find(|l| l.0 == "crosshair").unwrap().2, 0.0);
        assert_eq!(LAYERS.iter().filter(|l| l.2 == 2.0).count(), 5);
    }

    #[test]
    fn all_settings_have_valid_unique_keys() {
        let mut keys = std::collections::HashSet::new();
        for &(id, label, y) in LAYERS {
            for (axis, default) in [("x", 0.0), ("y", y)] {
                let key = format!("{id}_{axis}");
                assert!(keys.insert(key.clone()));
                assert!(SettingSpec::range(key, label, -200.0, 200.0, 1.0, default).check().is_ok());
            }
        }
    }
}
