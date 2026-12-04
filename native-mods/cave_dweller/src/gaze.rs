//! Server-authoritative encounter visibility and disappearance.
use mod_api::{AttachmentType, EntityRef, Holder, Host, LivingRef, ServerHost};

// A narrow, explicit cone; 15 degrees is a port tuning choice.
const CONE_COS: f64 = 0.965_925_826_289_068_3;
const UNSEEN_LIMIT: u32 = 100;
const ENCOUNTER_LIMIT: u32 = 600;

#[derive(Clone, Default)]
struct Visibility {
    spotted: bool,
    elapsed: u32,
    unseen: u32,
}

static VISIBILITY: AttachmentType<Visibility> = AttachmentType {
    namespace: "cave_dweller",
    name: "encounter_visibility",
    default: Visibility::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

fn inside_cone(eye: [f64; 3], view: [f64; 3], at: [f64; 3]) -> bool {
    let delta = [at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]];
    let distance = delta.iter().map(|v| v * v).sum::<f64>().sqrt();
    let norm = view.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !distance.is_finite() || !norm.is_finite() || distance < 0.001 || norm < 0.001 {
        return false;
    }
    let dot = delta.iter().zip(view).map(|(a, b)| a * b).sum::<f64>();
    dot / (distance * norm) >= CONE_COS
}

pub(crate) fn watching(host: &dyn Host, target: LivingRef, dweller: EntityRef) -> Option<bool> {
    let viewer = target.entity();
    if host.entity_type_key_id(viewer.kind(host)?) != "minecraft:player" {
        return Some(false);
    }
    let eye = viewer.eye_position(host)?;
    let view = viewer.view_vector(host)?;
    let at = dweller.eye_position(host)?;
    if !inside_cone(eye, view, at) {
        return Some(false);
    }
    target.has_line_of_sight(host, dweller)
}

impl Visibility {
    fn observe(&mut self, watched: bool) -> (bool, bool) {
        self.elapsed = self.elapsed.saturating_add(1);
        let first = watched && !self.spotted;
        self.spotted |= watched;
        self.unseen = if watched { 0 } else { self.unseen.saturating_add(1) };
        let leave = self.spotted && !watched
            && (self.unseen >= UNSEEN_LIMIT || self.elapsed >= ENCOUNTER_LIMIT);
        (first, leave)
    }
}

pub(crate) fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(mob) = host.mob(entity) else { return };
    let Some(target) = mob.target(host) else { return };
    let Some(watched) = watching(host, target, entity) else { return };
    let holder = Holder::Entity(entity.id());
    let Ok(mut visibility) = VISIBILITY.get(host, holder) else { return };
    let (first, leave) = visibility.observe(watched);
    if VISIBILITY.set(host, holder, visibility).is_err() {
        return;
    }
    if first {
        entity.play_sound(host, "cave_dweller:spotted", 1.0, 1.0);
    }
    if leave {
        entity.play_sound(host, "cave_dweller:disappear", 1.0, 1.0);
        entity.discard(host);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaze_cone_rejects_behind_and_side() {
        assert!(inside_cone([0.0; 3], [0.0, 0.0, 1.0], [0.1, 0.0, 4.0]));
        assert!(!inside_cone([0.0; 3], [0.0, 0.0, 1.0], [4.0, 0.0, 0.0]));
        assert!(!inside_cone([0.0; 3], [0.0, 0.0, 1.0], [0.0, 0.0, -4.0]));
    }

    #[test]
    fn first_sighting_and_unseen_timeout() {
        let mut state = Visibility::default();
        assert_eq!(state.observe(true), (true, false));
        assert_eq!(state.observe(true), (false, false));
        for _ in 0..UNSEEN_LIMIT - 1 {
            assert_eq!(state.observe(false), (false, false));
        }
        assert_eq!(state.observe(false), (false, true));
        assert_eq!(state.observe(true), (false, false));
    }
}
