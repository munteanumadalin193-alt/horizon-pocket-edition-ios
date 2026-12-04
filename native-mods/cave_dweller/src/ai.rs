//! Per-mob encounter behavior using the native goal selector and navigation.
use mod_api::{EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar, RandomSource};

use crate::gaze;

const STARE_TICKS: u32 = 100;
const FLEE_TICKS: u32 = 100;
const FLEE_DELAY: u32 = 10;
const REPATH_TICKS: u32 = 10;

pub(crate) struct DwellerGoals;

#[mod_api::horizon_part]
impl EntityPart for DwellerGoals {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(0, Encounter::default());
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Waiting,
    Stare(u32),
    Flee(u32),
    Chase,
}

impl Phase {
    fn advance(self, reroll: bool) -> Self {
        match self {
            Self::Stare(0 | 1) if reroll => Self::Chase,
            Self::Stare(0 | 1) => Self::Flee(FLEE_TICKS + FLEE_DELAY),
            Self::Stare(ticks) => Self::Stare(ticks - 1),
            Self::Flee(0 | 1) => Self::Chase,
            Self::Flee(ticks) => Self::Flee(ticks - 1),
            phase => phase,
        }
    }
}

#[derive(Default)]
struct Encounter {
    phase: Phase,
}

fn retreat(origin: [f64; 3], target: [f64; 3]) -> Option<[f64; 3]> {
    let dx = origin[0] - target[0];
    let dz = origin[2] - target[2];
    let length = dx.hypot(dz);
    if !length.is_finite() || length < 0.01 {
        return None;
    }
    Some([
        origin[0] + dx * 16.0 / length,
        origin[1],
        origin[2] + dz * 16.0 / length,
    ])
}

impl Goal for Encounter {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        if cx.mob().target(cx.host()).is_none() {
            self.phase = Phase::Waiting;
            return false;
        }
        self.phase == Phase::Waiting
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        let watched = cx.mob().target(cx.host()).is_some_and(|target| {
            gaze::watching(cx.host(), target, cx.mob().entity()) == Some(true)
        });
        self.phase = if watched {
            Phase::Stare(STARE_TICKS)
        } else { match cx.random().next_int_bound(3).unwrap_or(0) {
            0 => Phase::Chase,
            1 => Phase::Stare(STARE_TICKS),
            _ => Phase::Flee(FLEE_TICKS + FLEE_DELAY),
        }};
        cx.stop_navigation();
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        matches!(self.phase, Phase::Stare(_) | Phase::Flee(_))
            && cx.mob().target(cx.host()).is_some()
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        let Some(target) = cx.mob().target(cx.host())
            .and_then(|target| target.entity().position(cx.host()))
        else {
            self.phase = Phase::Waiting;
            return;
        };
        match self.phase {
            Phase::Stare(_) => {
                cx.stop_navigation();
                cx.look_at(target);
            }
            Phase::Flee(ticks) if ticks > FLEE_TICKS => {
                cx.stop_navigation();
                cx.look_at(target);
            }
            Phase::Flee(ticks) if ticks % REPATH_TICKS == 0 => {
                let origin = cx.mob().entity().position(cx.host());
                if let Some(destination) = origin.and_then(|p| retreat(p, target)) {
                    cx.move_to(destination, 1.5);
                }
            }
            _ => {}
        }
        let watched = cx.mob().target(cx.host()).and_then(|target| {
            gaze::watching(cx.host(), target, cx.mob().entity())
        });
        // Once the stare clock expires, wait for the player to look away,
        // unless the original encounter's random reroll ends the stare.
        if self.phase == Phase::Stare(1) && watched == Some(true) {
            if cx.random().next_int_bound(10).unwrap_or(9) == 0 {
                self.phase = Phase::Chase;
            }
        } else {
            let reroll = matches!(self.phase, Phase::Stare(1))
                && cx.random().next_int_bound(10).unwrap_or(9) == 0;
            self.phase = self.phase.advance(reroll);
        }
    }

    fn stop(&mut self, cx: &mut GoalContext<'_>) {
        cx.stop_navigation();
        if cx.mob().target(cx.host()).is_none() {
            self.phase = Phase::Waiting;
        } else {
            // Give MOVE and LOOK back to the template's melee and navigation goals.
            self.phase = Phase::Chase;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stare_counts_down_and_changes_phase() {
        let mut phase = Phase::Stare(STARE_TICKS);
        for _ in 0..STARE_TICKS - 1 {
            phase = phase.advance(false);
        }
        assert_eq!(phase, Phase::Stare(1));
        assert_eq!(phase.advance(true), Phase::Chase);
        assert_eq!(phase.advance(false), Phase::Flee(FLEE_TICKS + FLEE_DELAY));
    }

    #[test]
    fn retreat_moves_away_from_target() {
        assert_eq!(retreat([2.0, 10.0, 0.0], [0.0, 10.0, 0.0]), Some([18.0, 10.0, 0.0]));
        assert_eq!(retreat([0.0; 3], [0.0; 3]), None);
    }
}
