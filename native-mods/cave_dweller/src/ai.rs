//! A per-mob stare phase, followed by the template's ordinary AI.
//! This is deliberately not a replacement for the complete Java goal selector.
use mod_api::{EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar};

const STARE_TICKS: u32 = 100;

pub(crate) struct DwellerGoals;

#[mod_api::horizon_part]
impl EntityPart for DwellerGoals {
    fn register_goals(&self, goals: &mut GoalRegistrar<'_>) {
        goals.add_goal(0, Stare::default());
    }
}

#[derive(Default)]
struct Stare {
    remaining: u32,
    spent: bool,
}

impl Goal for Stare {
    fn flags(&self) -> GoalFlags {
        GoalFlags::MOVE.union(GoalFlags::LOOK)
    }

    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        !self.spent && cx.mob().target(cx.host()).is_some()
    }

    fn start(&mut self, cx: &mut GoalContext<'_>) {
        self.remaining = STARE_TICKS;
        self.spent = true;
        cx.stop_navigation();
    }

    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        self.remaining > 0 && cx.mob().target(cx.host()).is_some()
    }

    fn requires_update_every_tick(&self) -> bool {
        true
    }

    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        self.remaining = self.remaining.saturating_sub(1);
        cx.stop_navigation();
        let position = cx.mob().target(cx.host())
            .and_then(|target| target.entity().position(cx.host()));
        if let Some(position) = position {
            cx.look_at(position);
        }
    }
}
