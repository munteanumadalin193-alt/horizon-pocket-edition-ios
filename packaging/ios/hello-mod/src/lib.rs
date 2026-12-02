//! Hello: greet a player in chat when they join a world or server.
use mod_api::{self, Hooks, PlayerLoggedInEvent, ServerHost, Text};

#[derive(Default)]
struct HelloMod;

#[mod_api::horizon_mod]
impl Hooks for HelloMod {
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let line = format!("Hello, {}!", event.name);
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(line));
        }
    }
}

/// The entry linked into the iOS executable.
pub fn entry() -> mod_api::ModEntry {
    mod_api::ModEntry::new("hello", hooks())
}
