//! Collision-aware traversal for the chase phase.
use mod_api::{EntityRef, ServerHost};

const CRAWL_HEIGHT: f64 = 0.9;
const CLIMB_SPEED: f64 = 0.25;

#[derive(Debug, PartialEq, Eq)]
enum Traversal {
    Normal,
    LowGap,
    Climb,
}

fn classify(chasing: bool, above: bool, feet_blocked: bool, standing_blocked: bool, overhead_clear: bool) -> Traversal {
    if !chasing {
        return Traversal::Normal;
    }
    if !feet_blocked && standing_blocked {
        return Traversal::LowGap;
    }
    if above && feet_blocked && overhead_clear {
        return Traversal::Climb;
    }
    Traversal::Normal
}

pub(crate) fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(mob) = host.mob(entity) else { return };
    let Some(goals) = mob.goals(host) else { return };
    // The encounter goal owns movement while staring or fleeing.
    if goals.iter().any(|goal| goal.priority == 0 && goal.running) {
        return;
    }
    let Some(target) = mob.target(host) else { return };
    let Some(at) = entity.position(host) else { return };
    let Some(to) = target.entity().position(host) else { return };
    let Some(level) = entity.level(host) else { return };
    let Some([min, max]) = entity.bounding_box(host) else { return };
    let dx = to[0] - at[0];
    let dz = to[2] - at[2];
    let distance = dx.hypot(dz);
    if !distance.is_finite() || distance < 0.05 || distance > 16.0 {
        return;
    }
    let (x, z) = (dx / distance, dz / distance);
    let probe = |advance: f64, lift: f64, height: f64| {
        level.has_collisions(host, [
            min[0] + x * advance, min[1] + lift + 0.01, min[2] + z * advance,
            max[0] + x * advance, min[1] + lift + height, max[2] + z * advance,
        ])
    };
    let height = max[1] - min[1];
    let Some(feet) = probe(0.25, 0.0, CRAWL_HEIGHT.min(height)) else { return };
    let Some(standing) = probe(0.25, 0.0, height) else { return };
    let Some(overhead) = probe(0.0, CLIMB_SPEED, height) else { return };
    if classify(true, to[1] > at[1] + 0.5, feet, standing, !overhead) == Traversal::Climb {
        // Keep ordinary block collision enabled; the wall limits horizontal motion.
        entity.set_velocity(host, [x * 0.12, CLIMB_SPEED, z * 0.12]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_low_gap_but_not_solid_wall_or_open_space() {
        assert_eq!(classify(true, false, false, true, true), Traversal::LowGap);
        assert_eq!(classify(true, false, true, true, true), Traversal::Normal);
        assert_eq!(classify(true, false, false, false, true), Traversal::Normal);
    }

    #[test]
    fn climbing_starts_and_ends_with_wall_target_and_clearance() {
        assert_eq!(classify(true, true, true, true, true), Traversal::Climb);
        assert_eq!(classify(true, true, false, false, true), Traversal::Normal);
        assert_eq!(classify(true, false, true, true, true), Traversal::Normal);
        assert_eq!(classify(true, true, true, true, false), Traversal::Normal);
        assert_eq!(classify(false, true, true, true, true), Traversal::Normal);
    }
}
