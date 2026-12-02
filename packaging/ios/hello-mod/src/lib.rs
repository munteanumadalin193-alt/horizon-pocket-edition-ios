//! Hello: greet the local player when the client joins a world or server.
use mod_api::{self, ClientHost, ClientPlayerLoggingInEvent, Hooks, Text};

#[derive(Default)]
struct HelloMod;

#[mod_api::horizon_mod]
impl Hooks for HelloMod {
    fn client_player_logging_in(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut ClientPlayerLoggingInEvent,
    ) {
        let _ = host.chat_line(Text::literal("Hello!"));
    }
}

/// The entry linked into the iOS executable.
pub fn entry() -> mod_api::ModEntry {
    mod_api::ModEntry::new("hello", hooks())
}
