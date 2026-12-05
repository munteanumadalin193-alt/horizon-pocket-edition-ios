//! Remove the default shield blocking delay.
use mod_api::{DataLoadContext, Hooks, ModifyDefaultComponentsEvent};
use serde_json::{Map, Value};

#[derive(Default)]
struct ShieldOptimizer;

#[mod_api::horizon_mod]
impl Hooks for ShieldOptimizer {
    fn modify_default_components(
        &self,
        _: &dyn DataLoadContext,
        event: &mut ModifyDefaultComponentsEvent<'_, '_>,
    ) {
        optimize(event.item, event.components);
    }
}

fn optimize(item: &str, components: &mut Map<String, Value>) {
    if item != "minecraft:shield" {
        return;
    }
    if let Some(blocks) = components
        .get_mut("minecraft:blocks_attacks")
        .and_then(Value::as_object_mut)
    {
        blocks.insert("block_delay_seconds".into(), Value::from(0.0));
    }
}

pub fn entry() -> mod_api::ModEntry {
    mod_api::ModEntry::new("shield_optimizer", hooks())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn removes_shield_delay() {
        let mut components = json!({
            "minecraft:blocks_attacks": {"block_delay_seconds": 0.25, "other": true}
        })
        .as_object()
        .unwrap()
        .clone();
        optimize("minecraft:shield", &mut components);
        assert_eq!(
            components["minecraft:blocks_attacks"]["block_delay_seconds"],
            json!(0.0)
        );
        assert_eq!(components["minecraft:blocks_attacks"]["other"], json!(true));
    }

    #[test]
    fn leaves_non_shield_unchanged() {
        let mut components = json!({
            "minecraft:blocks_attacks": {"block_delay_seconds": 0.25}
        })
        .as_object()
        .unwrap()
        .clone();
        let original = components.clone();
        optimize("minecraft:stick", &mut components);
        assert_eq!(components, original);
    }

    #[test]
    fn ignores_missing_or_non_object_component() {
        let mut components = Map::new();
        optimize("minecraft:shield", &mut components);
        assert!(components.is_empty());
        components.insert("minecraft:blocks_attacks".into(), json!(false));
        let original = components.clone();
        optimize("minecraft:shield", &mut components);
        assert_eq!(components, original);
    }
}
