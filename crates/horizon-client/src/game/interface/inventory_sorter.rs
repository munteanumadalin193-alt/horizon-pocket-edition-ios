//! The Inventory Sorter package's buttons and ordinary container pickup clicks.
use super::{Game, Screen};
use horizon_client::{
    containers::BlockEntity,
    hud::HudBatch,
    menu::{self, Input},
    text::Text,
    ui, widgets,
};
use inventory_sorter::{Action, Slots, SortMode, Stack};
use mod_api::SettingValue;

struct Button {
    action: Action,
    rect: [f32; 4],
    label: &'static str,
    sprite: &'static str,
}

impl Button {
    fn contains(&self, (x, y): (f32, f32)) -> bool {
        let [left, top, w, h] = self.rect;
        x >= left && x < left + w && y >= top && y < top + h
    }
}

impl Game<'_> {
    /// Whether the stock player or unrestricted storage menu is open.
    fn inventory_sorter_storage(&self) -> Option<bool> {
        if self.screen != Screen::Inventory || self.station.is_some() || self.mount_active() {
            return None;
        }
        if self.remote.is_some() {
            return match self.remote_menu_type() {
                None | Some("inventory") => Some(false),
                Some(_) if self.remote_storage_open() => Some(true),
                _ => None,
            };
        }
        match self.container_kind() {
            None if self.container.is_none() && self.craft_size == 2 => Some(false),
            Some(BlockEntity::Chest(_))
                if self.chest_rows().is_some() || self.container_block_is_shulker() =>
            {
                Some(true)
            }
            _ => None,
        }
    }

    fn inventory_sorter_buttons(&self, batch: &HudBatch) -> Vec<Button> {
        let Some(storage) = self.inventory_sorter_storage() else {
            return Vec::new();
        };
        let read = |key| self.inventory_sorter_setting(key);
        if read("enabled") != Some(SettingValue::Toggle(true)) {
            return Vec::new();
        }
        let range = |key, fallback| match read(key) {
            Some(SettingValue::Range(value)) if value.is_finite() => value as f32,
            _ => fallback,
        };
        let mut actions = Vec::with_capacity(4);
        if storage {
            actions.push((
                Action::SortChest,
                "inventory_sorter.sort_chest",
                "sort_chest",
            ));
        }
        actions.push((
            Action::SortInventory,
            "inventory_sorter.sort_inventory",
            "sort_inventory",
        ));
        if storage && read("quick_stack") == Some(SettingValue::Toggle(true)) {
            actions.push((
                Action::QuickStack,
                "inventory_sorter.quick_stack",
                "quick_stack",
            ));
        }
        if storage && read("restock") == Some(SettingValue::Toggle(true)) {
            actions.push((Action::Restock, "inventory_sorter.restock", "restock"));
        }

        let image = self.container_image(batch);
        let [left, top, width, height] =
            [image.left, image.top, image.width, image.height].map(|n| n as f32);
        let size = range("button_size", 24.0).clamp(20.0, 36.0);
        let dx = range("offset_x", 0.0);
        let dy = range("offset_y", 0.0);
        let gap = 6.0;
        let length = (size + 2.0) * actions.len() as f32 - 2.0;
        let bottom = top + height;
        let right = left + width;
        let centered =
            (left + (width - length) / 2.0 + dx).clamp(0.0, (batch.width - length).max(0.0));
        let (x, y, vertical) = if batch.height - bottom >= size + 2.0 && batch.width >= length {
            (
                centered,
                (bottom + gap + dy).clamp(bottom + 2.0, batch.height - size),
                false,
            )
        } else if top >= size + 2.0 && batch.width >= length {
            (
                centered,
                (top - size - gap + dy).clamp(0.0, top - size - 2.0),
                false,
            )
        } else if batch.width - right >= size + 2.0 && batch.height >= length {
            (
                (right + gap + dx).clamp(right + 2.0, batch.width - size),
                (top + (height - length) / 2.0 + dy).clamp(0.0, batch.height - length),
                true,
            )
        } else {
            return Vec::new();
        };
        actions
            .into_iter()
            .enumerate()
            .map(|(i, (action, label, sprite))| {
                let step = i as f32 * (size + 2.0);
                Button {
                    action,
                    rect: if vertical {
                        [x, y + step, size, size]
                    } else {
                        [x + step, y, size, size]
                    },
                    label,
                    sprite,
                }
            })
            .collect()
    }

    pub(super) fn draw_inventory_sorter(&self, batch: &mut HudBatch) {
        let buttons = self.inventory_sorter_buttons(batch);
        let atlas = &self.gui.atlas;
        let active = self.carried.is_none();
        for button in &buttons {
            let [x, y, w, h] = button.rect;
            let hover = button.contains(self.cursor);
            let label = Text::tr(button.label, &[]);
            let sprite = format!("inventory_sorter:gui/sprites/{}", button.sprite);
            let has_icon = atlas.sprites.contains_key(&sprite);
            let caption = if has_icon {
                Text::literal("")
            } else {
                Text::tr(&format!("{}.short", button.label), &[])
            };
            ui::button_as(batch, atlas, x, y, w, h, &caption, active, hover, |rect| {
                widgets::Narratable::button(label.plain(), rect, active)
            });
            if has_icon {
                let side = w - 6.0;
                batch.sprite_scaled(
                    atlas,
                    &sprite,
                    x + 3.0,
                    y + 3.0,
                    side,
                    side,
                    if active { u32::MAX } else { 0xff808080 },
                );
            }
            if hover {
                self.draw_tooltip_lines(batch, &[(label, u32::MAX)], self.cursor.0, self.cursor.1);
            }
        }
    }

    pub(super) fn inventory_sorter_press(&mut self, right: bool) -> bool {
        let Some(renderer) = &self.renderer else {
            return false;
        };
        let batch = self.interface_batch([renderer.config.width, renderer.config.height]);
        let Some(button) = self
            .inventory_sorter_buttons(&batch)
            .into_iter()
            .find(|b| b.contains(self.cursor))
        else {
            return false;
        };
        self.last_inv_click = None;
        self.inv_drag = None;
        if !right && self.carried.is_none() {
            self.run_inventory_sorter(button.action);
        }
        true
    }

    fn run_inventory_sorter(&mut self, action: Action) {
        let container: Vec<_> = self
            .slots()
            .into_iter()
            .filter(|i| (300..500).contains(i))
            .collect();
        let storage = container.len();
        let slots: Vec<_> = (0..36).chain(container).collect();
        let stacks: Vec<_> = slots.iter().map(|&i| self.slot_view(i)).collect();
        let items = world_items!(self);
        let shulker = self.container_block_is_shulker()
            || self.remote_menu_type() == Some("minecraft:shulker_box");
        let names: Vec<_> = stacks
            .iter()
            .map(|s| s.as_ref().map(|s| self.hover_name(s).to_lowercase()))
            .collect();
        let snapshot: Vec<_> = stacks
            .iter()
            .enumerate()
            .map(|(i, stack)| {
                let stack = stack.as_ref()?;
                let identity = stacks[..i]
                    .iter()
                    .position(|s| {
                        s.as_ref()
                            .is_some_and(|s| s.same_item_same_components(stack))
                    })
                    .unwrap_or(i);
                Some(Stack {
                    identity,
                    id: &stack.item,
                    name: names[i].as_deref().unwrap_or_default(),
                    category: self.creative_screen.group_of(stack),
                    count: stack.count,
                    max: menu::item_max_stack(items, stack),
                    can_store: !shulker || menu::fits_inside_container_items(stack),
                    ordinary_pickup: horizon_client::bundle::Contents::of(items, stack).is_none(),
                })
            })
            .collect();
        let mode = match self.inventory_sorter_setting("sort_mode") {
            Some(SettingValue::Choice(1)) => SortMode::Name,
            Some(SettingValue::Choice(2)) => SortMode::Count,
            _ => SortMode::Category,
        };
        let ranges = Slots {
            storage: 36..36 + storage,
            main: 9..36,
            hotbar: 0..9,
        };
        let Some(plan) = inventory_sorter::plan(&snapshot, ranges, action, mode) else {
            return;
        };
        if plan.clicks.is_empty() {
            return;
        }

        // Check the batch with the actual slot rules before predicting or sending anything.
        let mut valid = false;
        self.menu_session(|menu, env, map| {
            for &i in &plan.clicks {
                if menu
                    .click(env, map(slots[i])? as i32, 0, Input::Pickup)
                    .is_err()
                {
                    return Some(false);
                }
            }
            valid = menu.carried.is_none()
                && menu.drops.is_empty()
                && slots.iter().zip(&plan.layout).all(|(&i, expected)| {
                    let Some(i) = map(i) else { return false };
                    match (menu.slot(i), expected) {
                        (None, None) => true,
                        (Some(actual), Some(wanted)) => {
                            actual.count == wanted.count
                                && stacks[wanted.identity]
                                    .as_ref()
                                    .is_some_and(|s| s.same_item_same_components(actual))
                        }
                        _ => false,
                    }
                });
            Some(false)
        });
        if valid {
            let ops: Vec<_> = plan
                .clicks
                .into_iter()
                .map(|i| (Some(slots[i]), 0, Input::Pickup))
                .collect();
            if self.menu_ops(&ops)
                && action != Action::SortInventory
                && self.remote.is_none()
                && let Some(pos) = self.container
            {
                self.container_changed(pos);
            }
        }
    }
}
