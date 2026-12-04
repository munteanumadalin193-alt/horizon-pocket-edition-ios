//! Server-side timed cave encounters, restricted to the Overworld.
use mod_api::{Host, LevelRef, LightLayer, ServerHost, SpawnReason};
use std::sync::Mutex;

const CHECK_INTERVAL: i64 = 200;
const COOLDOWN: i64 = 2400;
const MIN_DISTANCE: f64 = 24.0;
const MAX_DISTANCE: f64 = 48.0;
const MAX_ACTIVE: usize = 1;

#[derive(Default)]
struct Timer {
    next: Option<i64>,
    last: Option<i64>,
}

impl Timer {
    fn due(&mut self, now: i64) -> bool {
        if self.last.is_some_and(|last| now < last) {
            self.next = None;
        }
        self.last = Some(now);
        let next = *self.next.get_or_insert(now.saturating_add(CHECK_INTERVAL));
        if now < next {
            return false;
        }
        self.next = Some(now.saturating_add(CHECK_INTERVAL));
        true
    }

    fn spawned(&mut self, now: i64) {
        self.next = Some(now.saturating_add(COOLDOWN));
    }
}

static TIMER: Mutex<Option<(LevelRef, Timer)>> = Mutex::new(None);

fn cave_conditions(y: i32, sea: i32, block: i32, sky: i32) -> bool {
    y <= sea.saturating_sub(24) && (0..=3).contains(&block) && (0..=3).contains(&sky)
}

fn under_cap(active: usize) -> bool {
    active < MAX_ACTIVE
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

fn suitable(host: &dyn Host, level: LevelRef, p: [i32; 3], sea: i32) -> bool {
    let [x, y, z] = p;
    let Some(block) = level.brightness(host, mod_api::LightLayer::Block, p) else { return false };
    let Some(sky) = level.brightness(host, LightLayer::Sky, p) else { return false };
    if !cave_conditions(y, sea, block, sky) || level.can_see_sky(host, p) != Some(false) {
        return false;
    }
    if ![p, [x, y + 1, z]].into_iter().all(|cell| {
        level.fluid_state(host, cell).is_some_and(|fluid| fluid.is_empty())
    }) {
        return false;
    }
    let (x, y, z) = (f64::from(x), f64::from(y), f64::from(z));
    level.has_collisions(host, [x + 0.15, y + 0.01, z + 0.15, x + 0.85, y + 2.0, z + 0.85]) == Some(false)
        && level.has_collisions(host, [x + 0.15, y - 0.05, z + 0.15, x + 0.85, y, z + 0.85]) == Some(true)
}

pub(crate) fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    if host.level("minecraft:overworld") != Some(level) {
        return;
    }
    let Some(now) = level.game_time(host) else { return };
    {
        let Ok(mut slot) = TIMER.lock() else { return };
        if slot.as_ref().is_none_or(|(old, _)| *old != level) {
            *slot = Some((level, Timer::default()));
        }
        if !slot.as_mut().unwrap().1.due(now) {
            return;
        }
    }
    if !level.spawn_flags(host).is_some_and(|flags| flags.monsters)
        || !matches!(level.difficulty(host), Some("easy" | "normal" | "hard")) {
        return;
    }
    let Some(entities) = level.all_entities(host) else { return };
    let active = entities.iter().filter(|entity| {
        entity.kind(host).and_then(|kind| kind.id(host)).is_some_and(|id| id.as_str() == crate::ENTITY)
    }).count();
    if !under_cap(active) {
        return;
    }
    let Some(sea) = level.sea_level(host) else { return };
    let Some(players) = level.online_players(host) else { return };
    let mut viewers = Vec::new();
    for player in players {
        let entity = player.entity();
        let Some(pos) = entity.position(host) else { return };
        let Some(eye) = entity.eye_position(host) else { return };
        viewers.push((pos, eye, player.is_spectator(host) == Some(false) && player.is_creative(host) == Some(false)));
    }
    // Rotate a bounded search around eligible underground players each attempt.
    let rotation = (now.div_euclid(CHECK_INTERVAL).rem_euclid(16)) as usize;
    for &(origin, _, eligible) in &viewers {
        if !eligible || origin[1] > f64::from(sea - 24) {
            continue;
        }
        for i in 0..16 {
            let angle = ((i + rotation) % 16) as f64 * std::f64::consts::TAU / 16.0;
            let radius = 28.0 + (i % 3) as f64 * 6.0;
            for dy in [0, -3, 3, -6, 6] {
                let p = [(origin[0] + radius * angle.cos()).floor() as i32,
                    origin[1].floor() as i32 + dy,
                    (origin[2] + radius * angle.sin()).floor() as i32];
                let at = [f64::from(p[0]) + 0.5, f64::from(p[1]), f64::from(p[2]) + 0.5];
                if distance(origin, at) > MAX_DISTANCE || !suitable(host, level, p, sea) {
                    continue;
                }
                let center = [at[0], at[1] + 1.0, at[2]];
                if !viewers.iter().all(|(pos, eye, _)| {
                    distance(*pos, at) >= MIN_DISTANCE
                        && level.line_of_sight(host, *eye, center) == Some(false)
                }) {
                    continue;
                }
                let Some(occupants) = level.entities_in(host,
                    [at[0] - 0.35, at[1], at[2] - 0.35],
                    [at[0] + 0.35, at[1] + 2.0, at[2] + 0.35]) else { continue };
                if !occupants.is_empty() {
                    continue;
                }
                if let Some(entity) = level.spawn_mob(host, crate::ENTITY, at, SpawnReason::Event) {
                    entity.play_sound(host, "cave_dweller:ambient", 3.0, 1.0);
                    if let Ok(mut slot) = TIMER.lock() {
                        if let Some((_, timer)) = slot.as_mut() {
                            timer.spawned(now);
                        }
                    }
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_waits_retries_and_enforces_cooldown() {
        let mut timer = Timer::default();
        assert!(!timer.due(0));
        assert!(!timer.due(CHECK_INTERVAL - 1));
        assert!(timer.due(CHECK_INTERVAL));
        assert!(!timer.due(CHECK_INTERVAL));
        assert!(timer.due(2 * CHECK_INTERVAL));
        timer.spawned(2 * CHECK_INTERVAL);
        assert!(!timer.due(2 * CHECK_INTERVAL + COOLDOWN - 1));
        assert!(timer.due(2 * CHECK_INTERVAL + COOLDOWN));
        assert!(!timer.due(0));
    }

    #[test]
    fn requires_depth_and_both_light_layers() {
        assert!(cave_conditions(39, 63, 3, 0));
        assert!(!cave_conditions(40, 63, 0, 0));
        assert!(!cave_conditions(20, 63, 4, 0));
        assert!(!cave_conditions(20, 63, 0, 4));
    }

    #[test]
    fn only_one_active_encounter() {
        assert!(under_cap(0));
        assert!(!under_cap(1));
        assert!(!under_cap(2));
    }
}
