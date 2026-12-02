//! Native code mods compiled into this iOS app. Their checked packages ship beside the program.
use mod_platform::Side;

static BUILT: &[mod_platform::__private::native::BuiltMod] =
    &[mod_platform::__private::native::BuiltMod {
        id: "hello",
        version: "0.1.0",
        side: Side::Both,
    }];

/// The mod entries and validated adjacent packages for `horizon_mod_host::load_code`.
pub fn built() -> (
    Vec<mod_platform::ModEntry>,
    Vec<horizon_mod_host::SlotListener>,
    horizon_mod_package::runtime::Runtime,
) {
    let packages = std::env::current_exe()
        .map_err(|error| error.to_string())
        .and_then(|program| {
            horizon_mod_package::runtime::Runtime::load(&program, BUILT)
                .map_err(|error| error.to_string())
        });
    match packages {
        Ok(packages) => (
            vec![mod_platform::ModEntry::new("hello", crate::hooks())],
            Vec::new(),
            packages,
        ),
        Err(error) => {
            eprintln!("Horizon: the Hello mod is left out: {error}");
            Default::default()
        }
    }
}
