use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    SortChest,
    SortInventory,
    QuickStack,
    Restock,
}

#[derive(Clone, Copy)]
pub enum SortMode {
    Category,
    Name,
    Count,
}

/// The caller assigns the same identity only to stacks the game can merge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stack<'a> {
    pub identity: usize,
    pub id: &'a str,
    pub name: &'a str,
    pub category: usize,
    pub count: u32,
    pub max: u32,
    pub can_store: bool,
    pub ordinary_pickup: bool,
}

/// Ranges into the snapshot. Equipment and crafting slots are outside these ranges.
pub struct Slots {
    pub storage: Range<usize>,
    pub main: Range<usize>,
    pub hotbar: Range<usize>,
}

pub struct Plan<'a> {
    pub clicks: Vec<usize>,
    pub layout: Vec<Option<Stack<'a>>>,
}

struct Planner<'a> {
    plan: Plan<'a>,
    hand: Option<Stack<'a>>,
}

impl Planner<'_> {
    fn pickup(&mut self, i: usize) {
        self.plan.clicks.push(i);
        let slot = &mut self.plan.layout[i];
        if let (Some(hand), Some(target)) = (&mut self.hand, slot.as_mut())
            && hand.identity == target.identity
        {
            let moved = (target.max - target.count).min(hand.count);
            target.count += moved;
            hand.count -= moved;
            if hand.count == 0 {
                self.hand = None;
            }
        } else {
            std::mem::swap(&mut self.hand, slot);
        }
    }

    fn move_stack(&mut self, source: usize, target: usize) {
        self.pickup(source);
        self.pickup(target);
        if self.hand.is_some() {
            self.pickup(source);
        }
    }

    fn top_up(&mut self, source: usize, target: usize) {
        if let (Some(from), Some(to)) = (self.plan.layout[source], self.plan.layout[target])
            && from.ordinary_pickup
            && to.ordinary_pickup
            && from.identity == to.identity
            && to.count < to.max
        {
            self.move_stack(source, target);
        }
    }
}

pub fn plan<'a>(
    snapshot: &[Option<Stack<'a>>],
    slots: Slots,
    action: Action,
    mode: SortMode,
) -> Option<Plan<'a>> {
    if snapshot
        .iter()
        .flatten()
        .any(|s| s.count == 0 || s.count > s.max)
    {
        return None;
    }
    let mut planner = Planner {
        plan: Plan {
            clicks: Vec::new(),
            layout: snapshot.to_vec(),
        },
        hand: None,
    };
    match action {
        Action::SortChest | Action::SortInventory => {
            let range = if action == Action::SortChest {
                slots.storage
            } else {
                slots.main
            };
            for i in range.clone() {
                for j in i + 1..range.end {
                    planner.top_up(j, i);
                }
            }
            // A bundle intercepts occupied-slot pickups. An empty slot lets
            // us swap through three ordinary moves without opening a bundle.
            let has_buffer = range.clone().any(|i| planner.plan.layout[i].is_none());
            let indices: Vec<_> = range
                .filter(|&i| has_buffer || planner.plan.layout[i].is_none_or(|s| s.ordinary_pickup))
                .collect();
            let mut ordered: Vec<_> = indices
                .iter()
                .filter_map(|&i| planner.plan.layout[i])
                .collect();
            ordered.sort_by(|a, b| {
                match mode {
                    SortMode::Category => a.category.cmp(&b.category),
                    SortMode::Name => a.name.cmp(b.name),
                    SortMode::Count => b.count.cmp(&a.count),
                }
                .then(a.id.cmp(b.id))
                .then(b.count.cmp(&a.count))
            });
            for (pos, &i) in indices.iter().enumerate() {
                let wanted = ordered.get(pos).copied();
                if planner.plan.layout[i] != wanted {
                    let &j = indices[pos + 1..]
                        .iter()
                        .find(|&&j| planner.plan.layout[j] == wanted)?;
                    let layout = &planner.plan.layout;
                    let bundle_swap = layout[i].is_some()
                        && layout[j].is_some()
                        && [layout[i], layout[j]]
                            .into_iter()
                            .flatten()
                            .any(|s| !s.ordinary_pickup);
                    if bundle_swap {
                        let &buffer = indices[pos + 1..].iter().find(|&&k| layout[k].is_none())?;
                        planner.move_stack(i, buffer);
                        planner.move_stack(j, i);
                        planner.move_stack(buffer, j);
                    } else {
                        planner.move_stack(j, i);
                    }
                    if planner.hand.is_some() || planner.plan.layout[i] != wanted {
                        return None;
                    }
                }
            }
        }
        Action::QuickStack => {
            for source in slots.main {
                let Some(stack) = planner.plan.layout[source] else {
                    continue;
                };
                if !stack.can_store
                    || !snapshot[slots.storage.clone()]
                        .iter()
                        .flatten()
                        .any(|s| s.id == stack.id)
                {
                    continue;
                }
                for target in slots.storage.clone() {
                    planner.top_up(source, target);
                }
                if planner.plan.layout[source].is_some()
                    && let Some(target) = slots
                        .storage
                        .clone()
                        .find(|&i| planner.plan.layout[i].is_none())
                {
                    planner.move_stack(source, target);
                }
            }
        }
        Action::Restock => {
            for target in slots.hotbar.chain(slots.main) {
                for source in slots.storage.clone() {
                    planner.top_up(source, target);
                }
            }
        }
    }
    planner.hand.is_none().then_some(planner.plan)
}

#[cfg(test)]
mod tests;
