//! Native code mods compiled into this iOS app. Their checked packages ship beside the program.
use mod_platform::Side;

static BUILT: &[mod_platform::__private::native::BuiltMod] =
    &[mod_platform::__private::native::BuiltMod {
        id: "hello",
        version: "0.1.0",
        side: Side::Client,
    }];

/// The mod entries and validated adjacent packages for `horizon_mod_host::load_code`.
///
/// Do not silently turn a broken built-in package into an unmodded app: that made the
/// Mods page's native-mods.json banner say "1 mod" while the loader had no package to
/// register. Fail at startup with the package path and validation error instead.
pub fn built() -> (
    Vec<mod_platform::ModEntry>,
    Vec<horizon_mod_host::SlotListener>,
    horizon_mod_package::runtime::Runtime,
) {
    let program = std::env::current_exe()
        .unwrap_or_else(|error| panic!("Horizon: cannot locate the app executable for built-in mods: {error}"));
    let packages = horizon_mod_package::runtime::Runtime::load(&program, BUILT)
        .unwrap_or_else(|error| panic!("Horizon: built-in Hello mod package failed validation: {error}"));

    eprintln!("Horizon: mods built into this app: hello 0.1.0");
    (
        vec![hello_mod::entry()],
        Vec::new(),
        packages,
    )
}
