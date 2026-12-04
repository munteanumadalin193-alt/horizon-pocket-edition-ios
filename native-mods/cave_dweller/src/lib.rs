//! Native Cave Dweller prototype for Horizon 26.3.
use mod_api::{Hooks, Registrar, RegistrationContext};

mod ai;

#[derive(Default)]
struct CaveDweller;

#[mod_api::horizon_mod]
impl Hooks for CaveDweller {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar.entity_part("cave_dweller:cave_dweller", ai::DwellerGoals);
    }
}

/// Entry for a statically linked iOS build.
pub fn entry() -> mod_api::ModEntry {
    mod_api::ModEntry::new("cave_dweller", hooks())
}
