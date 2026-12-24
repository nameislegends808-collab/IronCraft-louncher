# IronCraft continuation prompt

Continue the IronCraft Launcher project from these files. Launcher-owned code must remain pure Rust (native egui UI and Rust engine). Do not write launcher code in Java, JavaScript, TypeScript, React, Kotlin or Tauri. Minecraft itself is an external Java game and must not be falsely described as rewritten in Rust.

The user requires a Windows build that runs without installing Rust. Therefore prefer the included `.github/workflows/windows-build.yml` hosted build. Rust is allowed on the CI build runner, not required on the player's PC. Store data on D: by default (`D:\IronCraft\data`) and keep Cargo build output on D: when compiling locally.

Read README.md, Cargo.toml and every source module first. Current implemented pieces: Rust egui shell, settings model, D: defaults, basic safe path joining, config save/load, rotating log, and tests. Current build has NOT been compiled in this environment because rustc/cargo are absent. Never claim it compiles until CI or local tests confirm.

Implement in small real tested stages:
1. Fix any CI compile/test issues. Improve atomic settings save (Windows-safe replace), migration tests and root path validation.
2. Implement official Mojang version manifest parsing and release/snapshot selection; async downloads with retries, cancellation, SHA-1 verification and bounded concurrency.
3. Download the correct Eclipse Temurin Java runtime for each Minecraft version automatically; no Java install required from player.
4. Build exact Minecraft launch args and start the game; capture logs and process exit/crash.
5. Microsoft OAuth device-code authentication; never ask for or log passwords; protect tokens using Windows DPAPI.
6. Separate instances and support Vanilla, then Fabric, Quilt, Forge, NeoForge with correct official metadata/installers.
7. Modrinth API and `.mrpack` import, dependency resolution, resource packs, shader packs, world backups, skin import from permitted sources.
8. Diagnostics: deterministic rules first; AI can propose actions, but only allowlisted operations run. Back up, verify and rollback.
9. Friends/presence/chat/server discovery and multiplayer only with a real server/LAN/hosted relay. No claims of offline internet multiplayer or unlimited map size.
10. Hardware-aware optimization with conservative RAM/GC/render recommendations and no guaranteed FPS claims.
11. Package signed installer/update process and publish release ZIP. Provide exact download/use instructions.

Use official Mojang/Microsoft endpoints and verify hashes. Respect licenses and do not redistribute game binaries/assets. Validate archives against path traversal. Avoid arbitrary command execution from AI. Test each feature and report exactly what works, what failed, and what remains. Never present placeholder UI as implemented functionality.
