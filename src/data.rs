//! Files that belong to the rules: read from disk at home, built in on the web.

use serde::de::DeserializeOwned;

/// Reads a tuning file from `assets/data`. A broken one stops the program at once.
pub fn load_ron<T: DeserializeOwned>(name: &str) -> T {
    let bytes = asset_bytes(&format!("data/{name}"));
    ron::de::from_bytes(&bytes).unwrap_or_else(|error| panic!("assets/data/{name}: {error}"))
}

/// The bytes of a file under `assets`.
#[cfg(not(target_arch = "wasm32"))]
pub fn asset_bytes(path: &str) -> Vec<u8> {
    let file = format!("{}/assets/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&file).unwrap_or_else(|error| panic!("{file}: {error}"))
}

#[cfg(target_arch = "wasm32")]
pub fn asset_bytes(path: &str) -> Vec<u8> {
    macro_rules! built_in {
        ($($name:literal),* $(,)?) => {
            match path {
                $($name => include_bytes!(concat!("../assets/", $name)).to_vec(),)*
                _ => panic!("{path} is not built in"),
            }
        };
    }
    built_in!("models/kit.ron", "maps/reliquary.map")
}
