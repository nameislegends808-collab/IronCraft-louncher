//! Minecraft runtime integration is added in the next engine milestone.
//! The launcher will download Mojang metadata and game assets only from official endpoints,
//! verify hashes, then run the external Java runtime. Minecraft itself remains Java software.

pub const VERSION_MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
