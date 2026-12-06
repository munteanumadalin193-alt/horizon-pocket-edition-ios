//! Mod Menu for Horizon Pocket Edition. The client owns screen and input integration.
use mod_api::Hooks;

mod runtime;
mod sprites;

pub use runtime::*;
pub use sprites::{BARS, FILTER_FUNNEL, cube_runs};

/// The original upstream package icon.
pub const PACKAGE_ICON: &[u8] = include_bytes!("../icon.png");

#[derive(Default)]
struct ModMenu;

#[mod_api::horizon_mod]
impl Hooks for ModMenu {}

/// Entry for Horizon PE's built-in mod table.
#[doc(hidden)]
pub mod horizon_pe_entry {
    pub fn entry() -> mod_api::ModEntry {
        mod_api::ModEntry::new(super::ID, super::hooks())
    }
}
