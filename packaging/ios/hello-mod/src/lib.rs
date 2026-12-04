//! Client-only animated welcome overlay, once per play login.
use mod_api::{
    self, ClientHost, ClientPlayerLoggingInEvent, GuiRenderPostEvent, Hooks,
    Registrar, RegistrationContext, SettingSpec,
};
use std::sync::Mutex;
use std::time::Instant;

const GREETINGS: [&str; 4] = ["HELLO!", "HEY!", "HI!", "WELCOME!"];

struct Greeting {
    text: &'static str,
    animation: u32,
    duration: f32,
    rgb: u32,
    scale: f32,
    position: u32,
    shadow: bool,
    started: Option<Instant>,
}

#[derive(Default)]
struct HelloMod {
    greeting: Mutex<Option<Greeting>>,
}

#[mod_api::horizon_mod]
impl Hooks for HelloMod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for spec in [
            SettingSpec::toggle("enabled", "Join greeting", true),
            SettingSpec::choice("greeting", "Greeting", ["Hello!", "Hey!", "Hi!", "Welcome!"], 0),
            SettingSpec::choice("animation", "Animation", ["Pop and fade", "Slide and fade", "Fade only", "None", "Fireworks"], 4),
            SettingSpec::range("duration", "Duration (seconds)", 2.0, 6.0, 0.5, 3.0),
            SettingSpec::color("color", "Custom hex color", 0xFF_FFFF),
            SettingSpec::choice("palette", "Color preset", ["Custom", "Gold", "Aqua", "Green", "Red", "White"], 0),
            SettingSpec::choice("scale", "Text scale", ["Small", "Normal", "Large"], 1),
            SettingSpec::choice("position", "Screen position", ["Top", "Center", "Bottom"], 1),
            SettingSpec::toggle("shadow", "Text shadow", true),
        ] {
            let _ = registrar.register_setting(spec);
        }
    }

    fn client_player_logging_in(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut ClientPlayerLoggingInEvent,
    ) {
        let Ok(mut state) = self.greeting.lock() else { return };
        *state = None;
        if !host.setting_bool("enabled").unwrap_or(true) {
            return;
        }
        let index = host.setting_choice("greeting").unwrap_or(0) as usize;
        *state = Some(Greeting {
            text: GREETINGS.get(index).copied().unwrap_or(GREETINGS[0]),
            animation: host.setting_choice("animation").unwrap_or(4),
            duration: host.setting_f64("duration").unwrap_or(3.0).clamp(2.0, 6.0) as f32,
            rgb: palette(host.setting_choice("palette").unwrap_or(0), host.setting_color("color").unwrap_or(0xFF_FFFF)),
            scale: match host.setting_choice("scale").unwrap_or(1) { 0 => 0.7, 2 => 1.4, _ => 1.0 },
            position: host.setting_choice("position").unwrap_or(1),
            shadow: host.setting_bool("shadow").unwrap_or(true),
            started: None,
        });
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if !host.on("hello") {
            return;
        }
        let Ok(mut state) = self.greeting.lock() else { return };
        let Some(greeting) = state.as_mut() else { return };
        // Start on the first playable frame, not during the loading screen.
        if !host.playing() || event.gui_hidden || !event.focused {
            if greeting.started.is_some_and(|start| start.elapsed().as_secs_f32() >= greeting.duration) {
                *state = None;
            }
            return;
        }
        let elapsed = greeting.started.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        if elapsed >= greeting.duration {
            *state = None;
            return;
        }
        let (alpha, zoom, slide) = motion(elapsed, greeting.duration, greeting.animation);
        let [w, h] = event.batch.size();
        if w <= 0.0 || h <= 0.0 || alpha == 0 {
            return;
        }
        // A compact pixel font keeps the title genuinely large using the public
        // DrawContext::fill API, which has no scaled-text method.
        let columns = (greeting.text.len() * 6 - 1) as f32;
        let size = ((h * 0.085 / 7.0).min(7.0) * greeting.scale * zoom).min(w * 0.8 / columns);
        let x = (w - columns * size) * 0.5;
        let center = match greeting.position { 0 => h * 0.22, 2 => h * 0.78, _ => h * 0.5 };
        let y = (center - 3.5 * size + slide).clamp(0.0, (h - 7.5 * size).max(0.0));
        if greeting.animation == 4 {
            fireworks(elapsed, greeting.duration, w, h, y + 3.5 * size, columns * size, size, |rect, color| {
                event.batch.fill(rect, color);
            });
        }
        let color = ((alpha as u32) << 24) | (greeting.rgb & 0xFF_FFFF);
        let shadow = ((alpha as u32 * 3 / 5) << 24) | 0x10_1010;
        if greeting.shadow {
        for (index, ch) in greeting.text.bytes().enumerate() {
            let gx = x + index as f32 * 6.0 * size;
            for (row, bits) in glyph(ch).into_iter().enumerate() {
                for col in 0..5 {
                    if bits & (1 << (4 - col)) != 0 {
                        let px = gx + col as f32 * size;
                        let py = y + row as f32 * size;
                        event.batch.fill([px + size * 0.5, py + size * 0.5, size, size], shadow);
                    }
                }
            }
        }
        }
        for (index, ch) in greeting.text.bytes().enumerate() {
            let gx = x + index as f32 * 6.0 * size;
            for (row, bits) in glyph(ch).into_iter().enumerate() {
                for col in 0..5 {
                    if bits & (1 << (4 - col)) != 0 {
                        event.batch.fill([gx + col as f32 * size, y + row as f32 * size, size, size], color);
                    }
                }
            }
        }
    }
}

fn palette(index: u32, custom: u32) -> u32 {
    match index {
        1 => 0xFF_AA00, 2 => 0x55_FFFF, 3 => 0x55_FF55,
        4 => 0xFF_5555, 5 => 0xFF_FFFF, _ => custom & 0xFF_FFFF,
    }
}

fn motion(t: f32, duration: f32, style: u32) -> (u8, f32, f32) {
    if style == 3 {
        return (255, 1.0, 0.0);
    }
    let enter = (t / 0.35).clamp(0.0, 1.0);
    let exit = ((duration - t) / 0.5).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - enter).powi(3);
    let alpha = (255.0 * eased.min(exit)).round() as u8;
    let zoom = if style == 4 {
        let overshoot = 1.0 + 2.7 * (enter - 1.0).powi(3) + 1.7 * (enter - 1.0).powi(2);
        0.65 + 0.35 * overshoot
    } else if style == 0 { 0.65 + 0.35 * eased } else { 1.0 };
    let slide = if style == 1 { 24.0 * (1.0 - eased) } else { 0.0 };
    (alpha, zoom, slide)
}

// Deterministic HUD particles: no world entities, networking, or per-frame allocation.
fn fireworks(t: f32, duration: f32, w: f32, h: f32, center: f32, title_width: f32, size: f32,
             mut fill: impl FnMut([f32; 4], u32)) {
    const COLORS: [u32; 6] = [0xFF_D54F, 0x55_FFFF, 0x55_FF55, 0xFF_7777, 0xFF_55FF, 0xFF_FFFF];
    let radius = (w.min(h) * 0.15).min(55.0);
    let fade = ((duration - t) / 0.5).clamp(0.0, 1.0);
    for burst in 0..4 {
        let age = t - (0.18 + burst as f32 * 0.26);
        if !(0.0..1.1).contains(&age) { continue; }
        let side = if burst % 2 == 0 { -1.0 } else { 1.0 };
        let cx = w * 0.5 + side * (title_width * 0.35 + radius * 0.35);
        let cy = center + if burst < 2 { -size * 6.5 } else { size * 6.5 };
        let p = age / 1.1;
        let spread = radius * (1.0 - (1.0 - p).powi(2));
        for i in 0..16 {
            let angle = i as f32 * std::f32::consts::TAU / 16.0 + burst as f32 * 0.43;
            let speed = 0.65 + ((i * 7 + burst * 3) % 9) as f32 * 0.055;
            let x = cx + angle.cos() * spread * speed;
            let y = cy + angle.sin() * spread * speed + radius * p * p * 0.32;
            let dot = (size * 0.55).clamp(1.0, 3.5) * (1.0 - p * 0.55);
            let alpha = (220.0 * (1.0 - p) * fade) as u32;
            let rgb = COLORS[(i + burst) % COLORS.len()];
            if x >= 0.0 && y >= 0.0 && x + dot <= w && y + dot <= h {
                // Keep the middle of the greeting clear.
                if (y - center).abs() > size * 4.5 || (x - w * 0.5).abs() > title_width * 0.5 {
                    fill([x, y, dot, dot], (alpha << 24) | rgb);
                }
            }
        }
    }
}

fn glyph(ch: u8) -> [u8; 7] {
    match ch {
        b'H' => [17,17,17,31,17,17,17],
        b'E' => [31,16,16,30,16,16,31],
        b'L' => [16,16,16,16,16,16,31],
        b'O' => [14,17,17,17,17,17,14],
        b'Y' => [17,17,10,4,4,4,4],
        b'I' => [31,4,4,4,4,4,31],
        b'W' => [17,17,17,21,21,27,17],
        b'C' => [14,17,16,16,16,17,14],
        b'M' => [17,27,21,21,17,17,17],
        b'!' => [4,4,4,4,4,0,4],
        _ => [0; 7],
    }
}

/// The entry linked into the iOS executable.
pub fn entry() -> mod_api::ModEntry {
    mod_api::ModEntry::new("hello", hooks())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_greetings_have_visible_glyphs() {
        for text in GREETINGS {
            assert!(text.bytes().all(|ch| glyph(ch).iter().any(|&row| row != 0)));
        }
    }
    #[test]
    fn fireworks_are_bounded_and_expire() {
        let mut count = 0;
        fireworks(0.65, 3.0, 320.0, 180.0, 90.0, 100.0, 3.0, |r, _| {
            assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= 320.0 && r[1] + r[3] <= 180.0);
            count += 1;
        });
        assert!(count > 0 && count <= 64);
        fireworks(3.0, 3.0, 320.0, 180.0, 90.0, 100.0, 3.0, |_, _| panic!("expired particle"));
    }
    #[test]
    fn animation_enters_holds_and_exits() {
        for style in [0, 1, 2, 4] {
            assert_eq!(motion(0.0, 3.0, style).0, 0);
            assert_eq!(motion(1.0, 3.0, style), (255, 1.0, 0.0));
            assert_eq!(motion(3.0, 3.0, style).0, 0);
        }
        assert_eq!(motion(0.0, 3.0, 3), (255, 1.0, 0.0));
    }
}
