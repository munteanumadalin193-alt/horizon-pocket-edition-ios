//! Render-only voxel occlusion for Horizon PE.
use mod_api::{Hooks, Registrar, RegistrationContext, SettingSpec, SettingValue};

mod voxel;

pub const ID: &str = "entity_culling";

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub enabled: bool,
    pub block_entities: bool,
    distance: f64,
    margin: f64,
}

impl Config {
    const DEFAULT_DISTANCE: f64 = 64.0;
    const DEFAULT_MARGIN: f64 = 0.25;

    pub fn read(mut setting: impl FnMut(&str) -> Option<SettingValue>) -> Option<Self> {
        let SettingValue::Toggle(enabled) = setting("enabled")? else {
            return None;
        };
        let block_entities =
            !matches!(setting("block_entities"), Some(SettingValue::Toggle(false)));
        let mut range = |key, min, max, default| match setting(key) {
            Some(SettingValue::Range(value)) if value.is_finite() => value.clamp(min, max),
            _ => default,
        };
        Some(Self {
            enabled,
            block_entities,
            distance: range("distance", 16.0, 128.0, Self::DEFAULT_DISTANCE),
            margin: range("margin", 0.0, 1.0, Self::DEFAULT_MARGIN),
        })
    }

    pub fn hides(
        self,
        target: Target,
        camera: [f64; 3],
        min: [f64; 3],
        max: [f64; 3],
        opaque: impl FnMut([i32; 3]) -> bool,
    ) -> bool {
        if !self.enabled
            || target == Target::Exempt
            || (target == Target::BlockEntity && !self.block_entities)
        {
            return false;
        }
        voxel::hidden(camera, min, max, self.distance, self.margin, opaque)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Entity,
    BlockEntity,
    /// Local player, glowing entities, bosses, beacons, and unbounded effects.
    Exempt,
}

fn settings() -> [SettingSpec; 4] {
    [
        SettingSpec::toggle("enabled", "entity_culling.enabled", true),
        SettingSpec::toggle("block_entities", "entity_culling.block_entities", true),
        SettingSpec::range(
            "distance",
            "entity_culling.distance",
            16.0,
            128.0,
            1.0,
            Config::DEFAULT_DISTANCE,
        ),
        SettingSpec::range(
            "margin",
            "entity_culling.margin",
            0.0,
            1.0,
            0.05,
            Config::DEFAULT_MARGIN,
        ),
    ]
}

impl Target {
    pub fn entity(local_player: bool, glowing: bool, boss: bool) -> Self {
        if local_player || glowing || boss {
            Self::Exempt
        } else {
            Self::Entity
        }
    }

    pub fn block_entity(beacon: bool) -> Self {
        if beacon {
            Self::Exempt
        } else {
            Self::BlockEntity
        }
    }
}

#[derive(Default)]
struct EntityCulling;

#[mod_api::horizon_mod]
impl Hooks for EntityCulling {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for spec in settings() {
            registrar
                .register_setting(spec)
                .expect("valid Entity Culling setting");
        }
    }
}

#[doc(hidden)]
pub mod horizon_pe_entry {
    pub fn entry() -> mod_api::ModEntry {
        mod_api::ModEntry::new(super::ID, super::hooks())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(enabled: bool, blocks: bool) -> Config {
        Config::read(|key| match key {
            "enabled" => Some(SettingValue::Toggle(enabled)),
            "block_entities" => Some(SettingValue::Toggle(blocks)),
            _ => None,
        })
        .unwrap()
    }

    const CAMERA: [f64; 3] = [0.5; 3];
    const MIN: [f64; 3] = [8.25, 0.25, 0.25];
    const MAX: [f64; 3] = [8.75, 0.75, 0.75];

    #[test]
    fn close_range_and_whitelisted_targets_never_trace() {
        let config = config(true, true);
        for target in [
            Target::entity(true, false, false),
            Target::entity(false, true, false),
            Target::entity(false, false, true),
            Target::block_entity(true),
        ] {
            assert!(!config.hides(target, CAMERA, MIN, MAX, |_| panic!("traced exemption")));
        }
        assert!(!config.hides(
            Target::Entity,
            CAMERA,
            [4.5, 0.25, 0.25],
            [5.0, 0.75, 0.75],
            |_| panic!("traced close target")
        ));
    }

    #[test]
    fn settings_defaults_and_independent_toggles() {
        let specs = settings();
        for spec in &specs {
            spec.check().unwrap();
        }
        let defaults = Config::read(|key| {
            specs
                .iter()
                .find(|spec| spec.key == key)
                .map(|spec| spec.read(None))
        })
        .unwrap();
        assert!(defaults.enabled && defaults.block_entities);
        assert_eq!(defaults.distance, 64.0);
        assert_eq!(defaults.margin, 0.25);
        let wall = |[x, _, _]: [i32; 3]| x == 3;
        assert!(!config(false, true).hides(Target::Entity, CAMERA, MIN, MAX, wall));
        assert!(!config(true, false).hides(Target::BlockEntity, CAMERA, MIN, MAX, wall));
        assert!(config(true, false).hides(Target::Entity, CAMERA, MIN, MAX, wall));
        assert!(defaults.hides(Target::BlockEntity, CAMERA, MIN, MAX, wall));
    }

    #[test]
    fn range_and_margin_adjust_visibility() {
        let wall = |p: [i32; 3]| p[0] == 3 && p[1] == 0 && p[2] == 0;
        let min = [20.0, 0.1, 0.1];
        let max = [20.5, 0.9, 0.9];
        let mut config = config(true, true);
        assert!(config.hides(Target::Entity, CAMERA, min, max, wall));
        config.distance = 16.0;
        assert!(!config.hides(Target::Entity, CAMERA, min, max, wall));

        config.distance = 64.0;
        let camera = [0.5, 0.98, 0.5];
        let min = [6.0, 0.85, 0.25];
        let max = [6.5, 0.99, 0.75];
        config.margin = 0.0;
        assert!(config.hides(Target::Entity, camera, min, max, wall));
        config.margin = 0.25;
        assert!(!config.hides(Target::Entity, camera, min, max, wall));
    }
}
