//! Native registration; the client bridge reads typed settings and real debug entries.
use mod_api::{Hooks, Registrar, RegistrationContext, SettingSpec};

const MODULES: &[(&str, &str, u32)] = &[
    ("fps", "FPS", 0x55ff55),
    ("coordinates", "Coordinates", 0x55ffff),
    ("facing", "Facing", 0xffaa00),
    ("biome", "Biome", 0x55ff55),
    ("lighting", "Lighting", 0xffff55),
    ("chunks", "Chunks", 0x55ffff),
    ("target_block", "Target Block", 0xffaa00),
    ("target_entity", "Target Entity", 0xff5555),
    ("memory", "Memory", 0xff55ff),
    ("system", "System Specs", 0xaaaaaa),
];

fn settings() -> Vec<SettingSpec> {
    let mut specs = vec![
        SettingSpec::toggle("enabled", "BetterF3 overlay", true),
        SettingSpec::toggle("shadow", "Text shadow", true),
        SettingSpec::color("value_color", "Value color", 0xffffff),
        SettingSpec::color("background_color", "Background color", 0x101010),
        SettingSpec::range("opacity", "Background opacity", 0.0, 1.0, 0.05, 0.55),
        SettingSpec::range("spacing", "Module spacing", 0.0, 3.0, 1.0, 1.0),
        SettingSpec::range("animation_ms", "Slide duration (ms)", 0.0, 500.0, 25.0, 200.0),
    ];
    for &(id, label, color) in MODULES {
        specs.push(SettingSpec::toggle(id, label, true));
        specs.push(SettingSpec::color(format!("{id}_color"), format!("{label} color"), color));
        specs.push(SettingSpec::toggle(format!("{id}_right"), format!("{label}: right column"), matches!(id, "target_block" | "target_entity" | "memory" | "system")));
    }
    specs
}

#[derive(Default)]
struct BetterF3;

#[mod_api::horizon_mod]
impl Hooks for BetterF3 {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for spec in settings() {
            registrar.register_setting(spec).expect("valid BetterF3 setting");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_are_valid_and_unique() {
        let mut keys = std::collections::HashSet::new();
        for spec in settings() {
            assert!(spec.check().is_ok());
            assert!(keys.insert(spec.key));
        }
    }
}
