//! Inventory Sorter settings and the click planner used by Horizon's container screens.
use mod_api::{Hooks, Registrar, RegistrationContext, SettingSpec};

mod plan;
pub use plan::{Action, Plan, Slots, SortMode, Stack, plan};

#[derive(Default)]
struct InventorySorter;

#[mod_api::horizon_mod]
impl Hooks for InventorySorter {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for spec in [
            SettingSpec::toggle("enabled", "inventory_sorter.enabled", true),
            SettingSpec::choice(
                "sort_mode",
                "inventory_sorter.sort_mode",
                [
                    "inventory_sorter.category",
                    "inventory_sorter.name",
                    "inventory_sorter.count",
                ],
                0,
            ),
            SettingSpec::toggle("quick_stack", "inventory_sorter.quick_stack", true),
            SettingSpec::toggle("restock", "inventory_sorter.restock", true),
            SettingSpec::range(
                "button_size",
                "inventory_sorter.button_size",
                20.0,
                36.0,
                2.0,
                24.0,
            ),
            SettingSpec::range(
                "offset_x",
                "inventory_sorter.offset_x",
                -48.0,
                48.0,
                2.0,
                0.0,
            ),
            SettingSpec::range(
                "offset_y",
                "inventory_sorter.offset_y",
                -32.0,
                32.0,
                2.0,
                0.0,
            ),
        ] {
            registrar
                .register_setting(spec)
                .expect("valid Inventory Sorter setting");
        }
    }
}

/// Entry used by the iOS built-in mod table.
pub mod horizon_pe_entry {
    pub fn entry() -> mod_api::ModEntry {
        mod_api::ModEntry::new("inventory_sorter", super::hooks())
    }
}
