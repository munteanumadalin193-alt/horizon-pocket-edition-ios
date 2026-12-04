//! Native Cave Dweller behavior and spawn registration.
use mod_api::{
    Hooks, Host, MobSpawnPositionCheckEvent, Registrar, RegistrationContext, SpawnCheck,
    SpawnReason,
};

mod ai;
mod gaze;
mod traversal;
mod spawning;
mod visual;

const ENTITY: &str = "cave_dweller:cave_dweller";

#[derive(Default)]
struct CaveDweller;

#[mod_api::horizon_mod]
impl Hooks for CaveDweller {
    fn register_entity_renderers(&self, _: &RegistrationContext, event: &mut mod_api::RegisterEntityRenderersEvent<'_>) {
        event.renderers.register(ENTITY.into(), std::sync::Arc::new(visual::DwellerRenderer));
    }

    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar.entity_part(ENTITY, ai::DwellerGoals);
    }

    fn entity_tick_post(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::EntityTickPostEvent<'_>,
    ) {
        if event.kind == ENTITY {
            if let Some(entity) = host.entity(event.entity) {
                traversal::tick(host, entity);
                gaze::tick(host, entity);
            }
        }
    }

    fn level_tick_post(&self, host: mod_api::HostSide, event: &mut mod_api::LevelTickPostEvent) {
        if let mod_api::HostSide::Server(host) = host {
            spawning::tick(host, event.level);
        }
    }

    fn mob_spawn_position_check(
        &self,
        _: &dyn Host,
        event: &mut MobSpawnPositionCheckEvent<'_>,
    ) {
        if event.kind == ENTITY
            && event.reason == SpawnReason::Natural
        {
            *event.result = SpawnCheck::Fail;
        }
    }
}

/// Entry for a statically linked iOS build.
pub fn entry() -> mod_api::ModEntry {
    mod_api::ModEntry::new("cave_dweller", hooks())
}
