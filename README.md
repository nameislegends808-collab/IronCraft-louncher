# IronCraft Launcher — Rust native Windows foundation

IronCraft is a native desktop launcher project. Launcher-owned application code is Rust + egui. It does not use JavaScript, TypeScript, React, Tauri, or Java for the launcher itself.

> **Current status:** this is an early foundation/preview, not yet a playable Minecraft launcher. The current UI, D: data-root defaults, settings persistence, safe relative-path helper, basic log rotation and CI build workflow are present. Mojang download/authentication, Java runtime management, loader installers, mod catalog, AI repair, and multiplayer backend are not implemented yet. Buttons that would falsely imply those features work are disabled or described honestly.

## No Rust installation on the player's PC

The player does not need Rust or Cargo. A compiled Windows `.exe` is the deliverable. This environment has no Rust toolchain, so it cannot produce or test that executable locally. The included GitHub Actions workflow builds it on a hosted Windows runner, where Rust is installed only on the build machine.

### Produce the first Windows build

1. Create an empty GitHub repository named `ironcraft-launcher`.
2. Upload/push the contents of this folder to the repository's `main` branch. Git must be installed only if you choose the command-line upload method; GitHub's web upload is also possible.
3. Open the repository's **Actions** tab.
4. Select **Build IronCraft for Windows** and click **Run workflow** (or let the first push trigger it).
5. Wait for the workflow to finish successfully.
6. Open that workflow run and download the `IronCraft-Windows-x64` artifact.
7. Extract the ZIP to `D:\IronCraft` and run `IronCraft.exe` (or `Start-IronCraft.bat`).

The compiled application is portable; the first Minecraft installation will still need internet to obtain game files/runtime. Do not download game binaries from unofficial mirrors.

## D: drive layout

On Windows the default launcher data directory is `D:\IronCraft\data`; logs/configuration are under `D:\IronCraft`. Settings expose a data-root field. If D: is absent, create it or change the data path in source/settings in a future build; the launcher must not silently move game data to another drive.

## Build locally (developers only)

Rust stable MSVC is required only to compile locally:

```powershell
cd D:\IronCraft\ironcraft_launcher
$env:CARGO_TARGET_DIR = 'D:\IronCraft\target'
cargo fmt --all -- --check
cargo test --all-targets
cargo build --release --target x86_64-pc-windows-msvc
```

## What is implemented in this snapshot

- Rust-native egui desktop window and navigation.
- D: default data-root and editable data-root setting.
- JSON settings persistence with schema field and temporary-file replacement.
- Safe relative path helper rejecting absolute paths, parent traversal and reserved Windows filenames.
- Basic append-only log with 2 MiB rotation.
- Unit tests for path traversal and Windows filename validation.
- GitHub Actions workflow to format-check, test and build a portable Windows x64 executable without installing Rust on the player's PC.
- Optimized release profile (LTO, one codegen unit, stripping, opt-level 3).

## Not yet implemented

- Mojang manifest parsing, verified game/library/assets download, Java runtime download and launch command generation.
- Microsoft OAuth device-code flow and protected token storage.
- Vanilla/Fabric/Quilt/Forge/NeoForge installation.
- Modrinth/CurseForge APIs, dependency resolution, `.mrpack` import, resource pack and skin management.
- Real AI model/provider integration and safe backup/rollback repair.
- Friends, chat, server browser, relay/signaling or voice service.

## Minecraft and legal/technical boundaries

Minecraft Java Edition itself remains Java software. IronCraft is Rust; it downloads and starts the legitimate game/runtime rather than rewriting Mojang's proprietary game in Rust. Online play requires a valid account and Microsoft's supported authentication. Offline play is limited to an already-installed compatible game/profile and does not enable internet multiplayer without a network. Multiplayer needs a server/LAN or hosted relay. No launcher can guarantee a world millions of kilometres wide without custom server/world engineering and game limitations work.
