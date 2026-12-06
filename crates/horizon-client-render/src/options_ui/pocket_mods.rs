// Copyright (c) 2026 Horizon Veinminer contributors
// Copyright (c) 2026 Horizon native mod contributors
// SPDX-License-Identifier: MIT

//! Horizon Pocket Edition's Mod Menu. Options owns its page and navigation.

use super::{Event, OptionsUi, Page, Settings};
use crate::{
    clipboard::{Clipboard, EditShortcut},
    hud::{HudAtlas, HudBatch, rgba},
    lang,
    text::Text,
    ui,
};
use mod_menu as m;
use std::{collections::HashMap, sync::Arc};
use winit::keyboard::KeyCode;

#[derive(Debug)]
pub(super) struct Menu {
    pub(super) search: ui::EditBox,
    filter: m::Filter,
    selected: Option<usize>,
    list_scroll: f32,
    detail_scroll: f32,
    icons: Option<HashMap<String, Arc<[u8]>>>,
}

impl Default for Menu {
    fn default() -> Self {
        let mut search = ui::EditBox::new(0.0, 0.0, 0.0, m::BUTTON_H);
        search.max_length = m::MAX_SEARCH;
        Self {
            search,
            filter: m::Filter::All,
            selected: None,
            list_scroll: 0.0,
            detail_scroll: 0.0,
            icons: None,
        }
    }
}

fn color(rgb: u32) -> u32 {
    rgba(
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
        255,
    )
}

fn rgb_of(c: [u8; 3]) -> u32 {
    rgba(c[0], c[1], c[2], 255)
}

/// The installed mods as the screen lists them.
fn entries(s: &Settings) -> Vec<m::Entry> {
    let mods = &s.mods;
    mods.installed
        .iter()
        .enumerate()
        .map(|(i, e)| m::Entry {
            id: e.id.clone(),
            title: e.title.clone(),
            description: e.description.clone(),
            on: mods.is_on(i),
            native: e.native.is_some() || e.problem.as_deref() == Some(crate::mod_list::NOT_BUILT),
            dev: e.dev,
            problem: e.problem.clone(),
            not_built: e.problem.as_deref() == Some(crate::mod_list::NOT_BUILT),
            has_settings: e
                .native
                .as_ref()
                .is_some_and(|page| !page.settings.is_empty()),
        })
        .collect()
}

/// Mod Menu's own icon: the blue square with the white list, each of its 16 pixels 2 wide.
fn draw_menu_icon(batch: &mut HudBatch, atlas: &HudAtlas, x: f32, y: f32) {
    let unit = m::ICON / 16.0;
    batch.fill(atlas, x, y, m::ICON, m::ICON, rgb_of(m::MENU_ICON_BLUE));
    for (col, row, len) in m::menu_icon_runs() {
        batch.fill(
            atlas,
            x + f32::from(col) * unit,
            y + f32::from(row) * unit,
            f32::from(len) * unit,
            unit,
            u32::MAX,
        );
    }
}

/// A mod's icon: a dark tile with a block in the mod's colour (grey while it is off); Mod Menu has
/// its own picture.
fn draw_icon(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    x: f32,
    y: f32,
    e: &m::Entry,
    png: Option<&str>,
) {
    if let Some(png) = png {
        batch.sprite_scaled(atlas, png, x, y, m::ICON, m::ICON, u32::MAX);
        return;
    }
    if m::is_self(e) {
        draw_menu_icon(batch, atlas, x, y);
        return;
    }
    let live = e.on && e.problem.is_none();
    let mut base = m::icon_rgb(&e.id);
    if !live {
        let grey = ((u32::from(base[0]) + u32::from(base[1]) + u32::from(base[2])) / 3) as u8;
        base = m::shade([grey, grey, grey], 0.8);
    }
    batch.fill(atlas, x, y, m::ICON, m::ICON, rgba(70, 70, 82, 255));
    batch.fill(
        atlas,
        x + 1.0,
        y + 1.0,
        m::ICON - 2.0,
        m::ICON - 2.0,
        rgba(26, 26, 32, 255),
    );
    let shades = [
        rgb_of(m::shade(base, 1.1)),
        rgb_of(m::shade(base, 0.75)),
        rgb_of(m::shade(base, 0.5)),
    ];
    for (col, row, len, shade) in m::cube_runs() {
        batch.fill(
            atlas,
            x + 2.0 + f32::from(col) * 2.0,
            y + 2.0 + f32::from(row) * 2.0,
            f32::from(len) * 2.0,
            2.0,
            shades[usize::from(shade) - 1],
        );
    }
}

/// A coloured tag; returns its width.
fn draw_badge(batch: &mut HudBatch, atlas: &HudAtlas, x: f32, y: f32, badge: &m::Badge) -> f32 {
    let label = lang::get(badge.key);
    let w = HudBatch::text_width(atlas, &label).ceil() + 6.0;
    let base = [
        (badge.rgb >> 16) as u8,
        (badge.rgb >> 8) as u8,
        badge.rgb as u8,
    ];
    batch.fill(atlas, x, y, w, 10.0, rgb_of(m::shade(base, 0.6)));
    batch.fill(atlas, x + 1.0, y + 1.0, w - 2.0, 8.0, rgb_of(base));
    batch.text(atlas, &label, x + 3.0, y + 1.0, u32::MAX, false);
    w
}

fn tone_color(tone: m::Tone) -> u32 {
    match tone {
        m::Tone::Text => color(0xD8D8D8),
        m::Tone::Dim => color(0x8C8C8C),
        m::Tone::Bad => color(0xFF7070),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_row(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    e: &m::Entry,
    x: f32,
    y: f32,
    w: f32,
    selected: bool,
    hover: bool,
    icon: Option<&str>,
) {
    let measure = |s: &str| HudBatch::text_width(atlas, s);
    if selected {
        batch.fill(atlas, x + 2.0, y, w - 4.0, m::ROW, u32::MAX);
        batch.fill(
            atlas,
            x + 3.0,
            y + 1.0,
            w - 6.0,
            m::ROW - 2.0,
            rgba(0, 0, 0, 255),
        );
    } else if hover {
        batch.fill(atlas, x + 2.0, y, w - 4.0, m::ROW, rgba(255, 255, 255, 40));
    }
    draw_icon(batch, atlas, x + 4.0, y + 2.0, e, icon);
    let text_x = x + 4.0 + m::ICON + 4.0;
    let live = e.on && e.problem.is_none();
    let badges = m::screen_badges(e);
    let badge_w: f32 = badges
        .iter()
        .map(|b| HudBatch::text_width(atlas, &lang::get(b.key)).ceil() + 6.0 + 3.0)
        .sum();
    let name = m::name_and_version(&e.title).0;
    let name = m::ellipsize(
        name,
        (w - (text_x - x) - 10.0 - badge_w).max(30.0),
        &measure,
    );
    let name_w = batch.text(
        atlas,
        &name,
        text_x,
        y + 4.0,
        if live { u32::MAX } else { color(0xA0A0A0) },
        true,
    );
    let mut bx = text_x + name_w + 4.0;
    for b in &badges {
        if bx + 20.0 > x + w - 8.0 {
            break;
        }
        bx += draw_badge(batch, atlas, bx, y + 3.0, b) + 3.0;
    }
    let no_description = lang::get("horizon.mod_menu.no_description");
    let (about, about_color) = match (&e.problem, e.description.trim()) {
        (Some(p), _) => (p.as_str(), color(0xFF8080)),
        (None, "") => (no_description.as_str(), color(0x707070)),
        (None, d) => (d, color(0xAAAAAA)),
    };
    let avail = w - (text_x - x) - 10.0;
    let mut lines = m::wrap(about, avail, &measure);
    if lines.len() > 2 {
        let more = format!("{}...", lines[1]);
        lines[1] = m::ellipsize(&more, avail, &measure);
    }
    for (i, line) in lines.iter().take(2).enumerate() {
        batch.text(
            atlas,
            line,
            text_x,
            y + 15.0 + 10.0 * i as f32,
            about_color,
            true,
        );
    }
}

impl Menu {
    pub(super) fn draw(
        &mut self,
        s: &Settings,
        batch: &mut HudBatch,
        atlas: &HudAtlas,
        cursor: (f32, f32),
        in_world: bool,
    ) {
        let entries = entries(s);
        let st = self;
        let l = m::layout(batch.width, batch.height);
        let shown = m::visible(&entries, &st.search.value, st.filter);
        if st.selected.is_none_or(|s| !shown.contains(&s)) {
            st.selected = shown.first().copied();
            st.detail_scroll = 0.0;
        }
        st.list_scroll = st
            .list_scroll
            .clamp(0.0, m::max_scroll(shown.len(), l.list.h));
        let measure = |text: &str| HudBatch::text_width(atlas, text);

        ui::list_background(batch, atlas, l.list.y, l.list.y + l.list.h, in_world);
        let m::Rect { x, y, w, h } = l.search;
        (st.search.x, st.search.y, st.search.width, st.search.height) = (x, y, w, h);
        st.search.message = lang::get("horizon.mod_menu.search");
        st.search.suggestion =
            (!st.search.focused && st.search.value.is_empty()).then(|| st.search.message.clone());
        st.search.draw(batch, atlas, None);
        let filter_hover = l.filter.contains(cursor.0, cursor.1);
        ui::button(
            batch,
            atlas,
            l.filter.x,
            l.filter.y,
            l.filter.w,
            l.filter.h,
            &Text::literal(""),
            true,
            filter_hover,
        );
        let funnel = if st.filter == m::Filter::All {
            u32::MAX
        } else {
            color(0xFFD35A)
        };
        for (dx, dy, fw, fh) in m::FILTER_FUNNEL {
            batch.fill(atlas, l.filter.x + dx, l.filter.y + dy, fw, fh, funnel);
        }
        batch.text(
            atlas,
            &Text::tr("horizon.mod_menu.showing", &[&shown.len()]).plain(),
            l.showing[0],
            l.showing[1],
            color(0xA0A0A0),
            true,
        );

        if st.filter != m::Filter::All {
            let label = lang::get(filter_key(st.filter));
            let label = m::ellipsize(&label, l.detail.w - 8.0, &measure);
            batch.text(
                atlas,
                &label,
                l.detail.x + 4.0,
                l.showing[1],
                color(0xFFD35A),
                true,
            );
        }

        let icons = st.icons.get_or_insert_with(|| {
            s.mods
                .info
                .iter()
                .filter_map(|(id, info)| {
                    let pixels = crate::pack_screen::load_icon(info.icon.as_deref()?)?;
                    Some((id.clone(), pixels))
                })
                .chain(
                    crate::pack_screen::load_icon(m::PACKAGE_ICON)
                        .map(|icon| (m::ID.to_owned(), icon)),
                )
                .collect()
        });
        let mut slots = 0..crate::hud::PACK_ICON_SLOTS;

        // The list.
        let first = batch.vertices.len();
        for (row, &index) in shown.iter().enumerate() {
            let y = l.list.y + row as f32 * m::ROW - st.list_scroll;
            if y + m::ROW < l.list.y || y > l.list.y + l.list.h {
                continue;
            }
            let hover = l.list.contains(cursor.0, cursor.1)
                && cursor.1 >= y
                && cursor.1 < y + m::ROW
                && cursor.0 < l.list.w - 6.0;
            let e = &entries[index];
            let icon = if m::is_self(e) {
                None // The original 16×16 list glyph stays legible at row size.
            } else {
                icon_slot(icons, &mut slots, batch, atlas, e)
            };
            draw_row(
                batch,
                atlas,
                e,
                l.list.x,
                y,
                l.list.w - 6.0,
                st.selected == Some(index),
                hover,
                icon.as_deref(),
            );
        }
        if entries.is_empty() {
            let note = &lang::get("horizon.mod_menu.empty");
            let nx = l.list.x + ((l.list.w - HudBatch::text_width(atlas, note)) / 2.0).floor();
            batch.text(atlas, note, nx, l.list.y + 20.0, color(0x8C8C8C), true);
        } else if shown.is_empty() {
            let note = &lang::get("horizon.mod_menu.no_matches");
            let nx = l.list.x + ((l.list.w - HudBatch::text_width(atlas, note)) / 2.0).floor();
            batch.text(atlas, note, nx, l.list.y + 20.0, color(0x8C8C8C), true);
        }
        batch.clip_since(
            first,
            l.list.x,
            l.list.y,
            l.list.x + l.list.w,
            l.list.y + l.list.h,
        );
        ui::scrollbar(
            batch,
            atlas,
            l.list.x + l.list.w - 6.0,
            l.list.y,
            l.list.y + l.list.h,
            shown.len() as f32 * m::ROW,
            st.list_scroll.trunc(),
        );

        // The detail pane.
        if let Some(e) = st.selected.and_then(|s| entries.get(s)) {
            let buttons = !m::is_self(e);
            let lines = m::body_lines(e, m::detail(&l, 0.0, buttons).width, &measure, lang::tr);
            let content = m::detail_height(lines.len(), buttons);
            st.detail_scroll = st.detail_scroll.clamp(0.0, (content - l.detail.h).max(0.0));
            let d = m::detail(&l, st.detail_scroll, buttons);
            let first = batch.vertices.len();
            let icon = icon_slot(icons, &mut slots, batch, atlas, e);
            draw_icon(batch, atlas, d.icon.x, d.icon.y, e, icon.as_deref());
            let name = m::name_and_version(&e.title).0;
            let name_w = batch.text(atlas, name, d.name[0], d.name[1], u32::MAX, true);
            let mut bx = d.name[0] + name_w + 5.0;
            for b in &m::screen_badges(e) {
                bx += draw_badge(batch, atlas, bx, d.name[1] - 1.0, b) + 3.0;
            }
            let info = m::info_pair(e, lang::tr);
            for (line, at) in info.iter().zip(d.info) {
                batch.text(atlas, line, at[0], at[1], color(0xA0A0A0), true);
            }
            if buttons {
                let inside = l.detail.contains(cursor.0, cursor.1);
                let can_toggle = !e.dev && !e.id.is_empty();
                let label = if e.on {
                    "horizon.mod_menu.turn_off"
                } else {
                    "horizon.mod_menu.turn_on"
                };
                let t = d.toggle;
                ui::button(
                    batch,
                    atlas,
                    t.x,
                    t.y,
                    t.w,
                    t.h,
                    &Text::translate(label, &[]),
                    can_toggle,
                    inside && can_toggle && t.contains(cursor.0, cursor.1),
                );
                let s = d.settings;
                ui::button(
                    batch,
                    atlas,
                    s.x,
                    s.y,
                    s.w,
                    s.h,
                    &Text::translate("horizon.mods.settings", &[]),
                    e.has_settings,
                    inside && e.has_settings && s.contains(cursor.0, cursor.1),
                );
            }
            for (i, line) in lines.iter().enumerate() {
                batch.text(
                    atlas,
                    &line.text,
                    d.body[0],
                    d.body[1] + m::LINE * i as f32,
                    tone_color(line.tone),
                    true,
                );
            }
            batch.clip_since(
                first,
                l.detail.x,
                l.detail.y,
                l.detail.x + l.detail.w,
                l.detail.y + l.detail.h,
            );
            ui::scrollbar(
                batch,
                atlas,
                l.detail.x + l.detail.w - 6.0,
                l.detail.y,
                l.detail.y + l.detail.h,
                content,
                st.detail_scroll.trunc(),
            );
        }

        ui::separators(batch, atlas, l.list.y, l.list.y + l.list.h, in_world);

        // The footer.
        let folder_hover = l.folder.contains(cursor.0, cursor.1);
        let folder = Text::translate("horizon.mod_menu.manage", &[]);
        ui::button(
            batch,
            atlas,
            l.folder.x,
            l.folder.y,
            l.folder.w,
            l.folder.h,
            &folder,
            true,
            folder_hover,
        );
        let done_hover = l.done.contains(cursor.0, cursor.1);
        ui::button(
            batch,
            atlas,
            l.done.x,
            l.done.y,
            l.done.w,
            l.done.h,
            &Text::translate("gui.done", &[]),
            true,
            done_hover,
        );
        if filter_hover {
            let tip = [Text::translate(filter_key(st.filter), &[])];
            ui::tooltip(batch, atlas, &tip, cursor);
        }
    }

    pub(super) fn scroll(
        &mut self,
        s: &Settings,
        size: (f32, f32),
        cursor: (f32, f32),
        amount: f32,
    ) {
        let l = m::layout(size.0, size.1);
        let pixels = amount * m::SCROLL_STEP;
        if l.detail.contains(cursor.0, cursor.1) {
            self.detail_scroll = (self.detail_scroll - pixels).max(0.0);
        } else if l.list.contains(cursor.0, cursor.1) {
            let count = m::visible(&entries(s), &self.search.value, self.filter).len();
            self.list_scroll =
                (self.list_scroll - pixels).clamp(0.0, m::max_scroll(count, l.list.h));
        }
    }

    pub(super) fn type_text(&mut self, text: &str) {
        if self.search.focused {
            self.search.insert_text(text);
            self.list_scroll = 0.0;
        }
    }

    pub(super) fn shortcut(
        &mut self,
        shortcut: EditShortcut,
        clipboard: &mut dyn Clipboard,
    ) -> bool {
        if !self.search.focused {
            return false;
        }
        if self.search.shortcut(shortcut, clipboard) {
            self.list_scroll = 0.0;
        }
        true
    }
}

impl OptionsUi {
    pub(super) fn pocket_mods(&self) -> bool {
        cfg!(target_os = "ios") && self.page() == Page::Mods
    }

    pub(super) fn pocket_mods_click(
        &mut self,
        s: &mut Settings,
        atlas: &HudAtlas,
        at: (f32, f32),
        size: (f32, f32),
        drag: bool,
    ) -> Vec<Event> {
        let l = m::layout(size.0, size.1);
        let (x, y) = at;
        let st = &mut self.pocket_mods;
        if drag {
            if st.search.focused {
                st.search.drag_to(atlas, x);
            }
            return Vec::new();
        }
        st.search.focused = l.search.contains(x, y);
        if st.search.focused {
            let m::Rect { x, y, w, h } = l.search;
            (st.search.x, st.search.y, st.search.width, st.search.height) = (x, y, w, h);
            st.search.click(atlas, at.0, self.shift, false);
            return Vec::new();
        }
        if l.done.contains(x, y) {
            let mut events = vec![Event::ButtonClick];
            events.extend(self.back(s));
            return events;
        }
        if l.folder.contains(x, y) {
            st.icons = None;
            self.show(Page::NativeGame);
            return vec![Event::ButtonClick, Event::ListMods];
        }
        if l.filter.contains(x, y) {
            st.filter = st.filter.next();
            st.list_scroll = 0.0;
            return vec![Event::ButtonClick];
        }
        let entries = entries(s);
        let shown = m::visible(&entries, &st.search.value, st.filter);
        if let Some(row) = m::row_at(&l, st.list_scroll, shown.len(), x, y) {
            st.selected = Some(shown[row]);
            st.detail_scroll = 0.0;
        } else if l.detail.contains(x, y)
            && let Some(i) = st.selected.filter(|i| shown.contains(i))
            && let Some(e) = entries.get(i)
            && !m::is_self(e)
        {
            let d = m::detail(&l, st.detail_scroll, true);
            if d.toggle.contains(x, y) && !e.dev && !e.id.is_empty() {
                s.mods.toggle(i);
                return vec![Event::ButtonClick, Event::ModToggled(i), Event::Changed];
            }
            if d.settings.contains(x, y) && e.has_settings {
                self.show(Page::NativeMod(i));
                return vec![Event::ButtonClick, Event::NativeSettings(i)];
            }
        }
        Vec::new()
    }

    pub(super) fn pocket_mods_key(
        &mut self,
        s: &mut Settings,
        key: KeyCode,
        text: Option<&str>,
        shift: bool,
    ) -> Vec<Event> {
        if key == KeyCode::Escape {
            self.pocket_mods.search.focused = false;
            return self.back(s);
        }
        let st = &mut self.pocket_mods;
        let ctrl = self.modifiers & crate::mod_list::CONTROL != 0;
        if st.search.focused {
            if matches!(key, KeyCode::Enter | KeyCode::NumpadEnter) {
                st.search.focused = false;
            } else if st.search.key(key, ctrl, shift) {
                if matches!(key, KeyCode::Backspace | KeyCode::Delete) {
                    st.list_scroll = 0.0;
                }
            } else if !ctrl && let Some(text) = text {
                st.type_text(text);
            }
        }
        let entries = entries(s);
        let shown = m::visible(&entries, &st.search.value, st.filter);
        let at = shown.iter().position(|&i| Some(i) == st.selected);
        let l = m::layout(self.size.0, self.size.1);
        let page = ((l.list.h / m::ROW).floor() as i32 - 1).max(1);
        let next = match key {
            KeyCode::ArrowDown => m::step(shown.len(), at, 1),
            KeyCode::ArrowUp => m::step(shown.len(), at, -1),
            KeyCode::PageDown => m::step(shown.len(), at, page),
            KeyCode::PageUp => m::step(shown.len(), at, -page),
            KeyCode::Home if !st.search.focused => m::step(shown.len(), None, 1),
            KeyCode::End if !st.search.focused => m::step(shown.len(), None, -1),
            _ => None,
        };
        if let Some(row) = next {
            st.selected = Some(shown[row]);
            st.detail_scroll = 0.0;
            st.list_scroll = m::scroll_into_view(st.list_scroll, row, l.list.h);
        }
        Vec::new()
    }
}

fn filter_key(filter: m::Filter) -> &'static str {
    match filter {
        m::Filter::All => "horizon.mod_menu.filter.all",
        m::Filter::On => "horizon.mod_menu.filter.on",
        m::Filter::Off => "horizon.mod_menu.filter.off",
        m::Filter::Native => "horizon.mod_menu.filter.native",
        m::Filter::Content => "horizon.mod_menu.filter.content",
    }
}

fn icon_slot(
    icons: &HashMap<String, Arc<[u8]>>,
    slots: &mut std::ops::Range<usize>,
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    entry: &m::Entry,
) -> Option<String> {
    let icon = icons.get(&entry.id)?;
    crate::pack_screen::write_icon_slot(slots.next()?, icon, atlas, &mut batch.patches)
}
