//! Files that belong to the rules: read from disk at home, built in on the web.

use serde::de::DeserializeOwned;

/// Reads a tuning file from `assets/data`. A broken one stops the program at once.
pub fn load_ron<T: DeserializeOwned>(name: &str) -> T {
    let bytes = asset_bytes(&format!("data/{name}"));
    ron::de::from_bytes(&bytes).unwrap_or_else(|error| panic!("assets/data/{name}: {error}"))
}

/// The folder that holds `assets`: what the engine's own variable says, beside the program
/// when it was unpacked from a release, else where it was built.
#[cfg(not(target_arch = "wasm32"))]
pub fn home() -> &'static str {
    static HOME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HOME.get_or_init(|| {
        let beside = || {
            let folder = std::env::current_exe().ok()?.parent()?.to_path_buf();
            let there = folder.join("assets/data").is_dir();
            there.then(|| folder.to_string_lossy().into_owned())
        };
        std::env::var("BEVY_ASSET_ROOT")
            .ok()
            .or_else(beside)
            .unwrap_or_else(|| env!("CARGO_MANIFEST_DIR").to_string())
    })
}

/// The bytes of a file under `assets`.
#[cfg(not(target_arch = "wasm32"))]
pub fn asset_bytes(path: &str) -> Vec<u8> {
    let file = format!("{}/assets/{path}", home());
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
    built_in!(
        "data/chapters.ron",
        "data/classes.ron",
        "data/companions.ron",
        "data/figures.ron",
        "data/foes.ron",
        "data/folk.ron",
        "data/loot.ron",
        "data/moods.ron",
        "data/sites.ron",
        "data/sounds.ron",
        "data/talents.ron",
        "data/ui_charts.ron",
        "data/ui_frames.ron",
        "data/ui_icons.ron",
        "models/kit.ron",
        "maps/bastion.map",
        "maps/reliquary.map",
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_web_has_every_rule_file_built_in() {
        let root = env!("CARGO_MANIFEST_DIR");
        for (folder, ending) in [("data", "ron"), ("maps", "map")] {
            for file in std::fs::read_dir(format!("{root}/assets/{folder}")).unwrap() {
                let name = file.unwrap().file_name().into_string().unwrap();
                let entry = format!("\"{folder}/{name}\"");
                assert!(
                    !name.ends_with(ending) || include_str!("data.rs").contains(&entry),
                    "{entry} is not built in"
                );
            }
        }
    }
}
