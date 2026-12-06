use super::*;

fn stack(identity: usize, id: &'static str, count: u32) -> Stack<'static> {
    Stack {
        identity,
        id,
        count,
        name: id,
        category: 0,
        max: 64,
        can_store: true,
        ordinary_pickup: true,
    }
}

fn run<'a>(stacks: &[Option<Stack<'a>>], action: Action, mode: SortMode) -> Plan<'a> {
    plan(
        stacks,
        Slots {
            storage: 0..4,
            main: 4..8,
            hotbar: 8..9,
        },
        action,
        mode,
    )
    .unwrap()
}

#[test]
fn merges_to_the_limit_and_keeps_different_components_and_unstackables() {
    let dirt = stack(0, "dirt", 40);
    let named = stack(1, "dirt", 8);
    let result = run(
        &[Some(dirt), Some(named), Some(dirt), None],
        Action::SortChest,
        SortMode::Category,
    );
    assert_eq!(
        result.layout,
        [
            Some(Stack { count: 64, ..dirt }),
            Some(Stack { count: 16, ..dirt }),
            Some(named),
            None,
        ]
    );
    let tool = Stack {
        max: 1,
        ..stack(2, "sword", 1)
    };
    let damaged = Stack {
        identity: 3,
        ..tool
    };
    let result = run(
        &[Some(tool), None, Some(tool), Some(damaged)],
        Action::SortChest,
        SortMode::Count,
    );
    assert_eq!(result.layout, [Some(tool), Some(tool), Some(damaged), None]);
}

#[test]
fn orders_by_creative_group_display_name_or_count() {
    let a = Stack {
        name: "Zeta",
        category: 1,
        ..stack(0, "a", 24)
    };
    let b = Stack {
        name: "Alpha",
        category: 2,
        ..stack(1, "b", 1)
    };
    let c = Stack {
        name: "Beta",
        category: 0,
        ..stack(2, "c", 5)
    };
    let input = [Some(a), Some(b), Some(c), None];
    for (mode, order) in [
        (SortMode::Category, [c, a, b]),
        (SortMode::Name, [b, c, a]),
        (SortMode::Count, [a, c, b]),
    ] {
        assert_eq!(
            run(&input, Action::SortChest, mode).layout,
            [Some(order[0]), Some(order[1]), Some(order[2]), None]
        );
    }
}

#[test]
fn inventory_sort_clicks_only_the_main_slots() {
    let a = stack(0, "a", 7);
    let b = stack(1, "b", 21);
    let input = [
        Some(a),
        None,
        None,
        None,
        None,
        Some(b),
        Some(a),
        None,
        Some(a),
        Some(b),
    ];
    let result = run(&input, Action::SortInventory, SortMode::Category);
    assert_eq!(
        result.layout,
        [
            Some(a),
            None,
            None,
            None,
            Some(a),
            Some(b),
            None,
            None,
            Some(a),
            Some(b)
        ]
    );
    assert!(result.clicks.iter().all(|i| (4..8).contains(i)));
}

#[test]
fn quick_stack_matches_item_type_but_merges_exact_components_only() {
    let a = stack(0, "a", 60);
    let plain = Stack { count: 8, ..a };
    let named = stack(1, "a", 3);
    let b = stack(2, "b", 1);
    let blocked = Stack {
        can_store: false,
        identity: 3,
        ..a
    };
    let input = [
        Some(a),
        None,
        None,
        None,
        Some(plain),
        Some(named),
        Some(b),
        Some(blocked),
        Some(plain),
    ];
    assert_eq!(
        run(&input, Action::QuickStack, SortMode::Name).layout,
        [
            Some(Stack { count: 64, ..a }),
            Some(Stack { count: 4, ..a }),
            Some(named),
            None,
            None,
            None,
            Some(b),
            Some(blocked),
            Some(plain),
        ]
    );
}

#[test]
fn restock_prioritizes_hotbar_and_only_tops_up_exact_matches() {
    let a = stack(0, "a", 10);
    let named = stack(1, "a", 5);
    let b = stack(2, "b", 12);
    let input = [
        Some(a),
        Some(named),
        None,
        Some(b),
        Some(a),
        None,
        None,
        None,
        Some(Stack { count: 60, ..a }),
    ];
    assert_eq!(
        run(&input, Action::Restock, SortMode::Name).layout,
        [
            None,
            Some(named),
            None,
            Some(b),
            Some(Stack { count: 16, ..a }),
            None,
            None,
            None,
            Some(Stack { count: 64, ..a }),
        ]
    );
}

#[test]
fn bundles_use_an_empty_buffer_when_the_sort_needs_a_swap() {
    let bundle = Stack {
        ordinary_pickup: false,
        max: 1,
        ..stack(0, "bundle", 1)
    };
    let a = stack(1, "a", 1);
    let result = run(
        &[Some(bundle), Some(a), None, None],
        Action::SortChest,
        SortMode::Category,
    );
    assert_eq!(result.layout, [Some(a), Some(bundle), None, None]);
    assert_eq!(result.clicks, [0, 2, 1, 0, 2, 1]);
}
