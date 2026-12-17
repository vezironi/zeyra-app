<p align="center">
  <img src="docs/readme/icon.png" width="96" height="96" alt="Zeyra icon">
</p>

<h1 align="center">Zeyra — development</h1>

<p align="center">
  <img src="https://github.com/vezironi/zeyra-app/actions/workflows/ci.yml/badge.svg?branch=dev" alt="CI">
  <img src="https://img.shields.io/badge/branch-dev-9B6BFF" alt="Branch: dev">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-stable-000000?logo=rust&logoColor=white" alt="Rust stable">
  <img src="https://img.shields.io/badge/React-TypeScript-3178C6?logo=typescript&logoColor=white" alt="React + TypeScript">
  <img src="https://img.shields.io/badge/Node-24-5FA04E?logo=nodedotjs&logoColor=white" alt="Node 24">
  <img src="https://img.shields.io/badge/pnpm-12-F69220?logo=pnpm&logoColor=white" alt="pnpm 12">
  <br>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 | 11">
  <img src="https://img.shields.io/badge/Linux-deb%20%7C%20rpm%20%7C%20AppImage-FCC624?logo=linux&logoColor=black" alt="Linux">
  <a href="https://buymeacoffee.com/vezironidev"><img src="https://img.shields.io/badge/Buy%20me%20a%20coffee-FFDD00?logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

> This is the README of the `dev` branch, for contributors. The user README lives on `main`.

Zeyra is a computer care app for Windows and Linux: Rust core, Tauri 2 shell, React + TypeScript interface.

<p align="center">
  <img src="docs/readme/home.png" width="820" alt="Zeyra home screen">
</p>

<table>
  <tr>
    <td><img src="docs/readme/smart-care.png" alt="Smart Care"></td>
    <td><img src="docs/readme/disk-map.png" alt="Disk Map"></td>
    <td><img src="docs/readme/apps.png" alt="Apps"></td>
  </tr>
  <tr>
    <td align="center"><b>Smart Care</b></td>
    <td align="center"><b>Disk Map</b></td>
    <td align="center"><b>Apps</b></td>
  </tr>
</table>

## Branches

| Branch | Purpose |
|---|---|
| `dev` | All development happens here. |
| `main` | Release branch. `dev` is merged in only at release time; releases come from `v*` tags on `main`. |

`README.md` on `main` is written for users, so it conflicts when `dev` is merged into `main`.
Keep the one from `main`: `git checkout --ours README.md && git add README.md`.

## Layout

| Path | Contents |
|---|---|
| `crates/zeyra-core` | All the logic: scan rules, safety policy, the single deletion gate (`Engine::clean`), trash and undo, history (SQLite), disk index, duplicates, apps, startup items, security status, icons. Tested without Tauri. |
| `crates/zeyra-core/tests` | Integration tests; they use temporary folders and a fake trash (`FakeTrash`). |
| `src-tauri` | Tauri shell: commands (`src/commands.rs`), plugins (`src/main.rs`), permissions (`capabilities/`), icons, release config (`tauri.release.conf.json`), NSIS hook (`windows/hooks.nsh`). |
| `ui` | React + TypeScript + Vite. Screens in `src/screens`, shared parts in `src/components`, strings in `src/i18n/{tr,en}.ts`. `src/bindings` is generated from the core; don't edit it by hand. |
| `docs` | Designs (`superpowers/specs`), plans (`superpowers/plans`), verification notes and screenshots (`dogrulama`), decisions and deferred work (`kararlar-ve-ertelenenler.md`). |
| `.github/workflows` | `ci.yml` (format, clippy, core tests on Windows and Ubuntu) and `release.yml` (signed releases). |

## Requirements

- **Rust** stable, with `clippy` and `rustfmt`.
- **Node 24.** jsdom's `undici` needs a zstd function that Node 22.12 doesn't have.
- **pnpm 12** (`package.json` > `packageManager`).
- **Windows:** WebView2 (built into Windows 10/11).
- **Linux:**
  ```sh
  sudo apt-get install -y build-essential curl file wget patchelf libwebkit2gtk-4.1-dev \
    libayatana-appindicator3-dev librsvg2-dev libssl-dev libxdo-dev
  ```

## Run

```sh
pnpm install
pnpm tauri dev
```

The interface is served by Vite at `http://127.0.0.1:1420` and reloads in the window as you edit. Rust changes rebuild
the app.

To drive the app from outside (screenshots, clicks), open WebView2's debugging port:

```sh
WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333 ./target/debug/zeyra.exe
```

## Checks

Before every commit:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p zeyra-core          # also regenerates the TypeScript bindings (ui/src/bindings)
pnpm --dir ui exec tsc --noEmit
pnpm --dir ui test --run
```

Notes:
- `tests/real_trash.rs` puts temporary files in the real Recycle Bin and restores them; the Windows shell can make it slow.
- Windows registry tests only write under `HKCU\Software\ZeyraTest-<uuid>` and remove it.
- No test uninstalls real apps or moves user files; try those by hand with temporary files.
- Every behaviour change starts with a test that fails first.

### On Linux (WSL)

Copy the project to the Linux file system inside WSL and build there (`/mnt/c` is slow). To open the app on an
invisible screen:

```sh
Xvfb :99 -screen 0 1280x860x24 &
DISPLAY=:99 GDK_BACKEND=x11 WEBKIT_DISABLE_DMABUF_RENDERER=1 ./target/release/zeyra
```

Without `GDK_BACKEND=x11` the window opens on the Windows desktop through WSLg.

## Releasing

1. Bump the version: `src-tauri/tauri.conf.json` > `version` and `Cargo.toml` > `[workspace.package] version`.
2. Merge `dev` into `main` (mind the README conflict above).
3. Tag on `main` and push only the tag: `git tag v0.2.0 && git push origin v0.2.0`.
4. `release.yml` signs the Windows (nsis) and Linux (deb, rpm, AppImage) packages and puts them, with `latest.json`,
   in a **draft** release.
5. Review the draft on GitHub and publish it; installed apps see the update only then.

You need:
- A public repository; otherwise installed apps can't reach `latest.json`.
- GitHub secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The public key is in
  `src-tauri/tauri.conf.json` > `plugins.updater.pubkey`. If the private key is lost, installed versions refuse later
  updates.
- To try a signed package locally, put both variables in the environment and run
  `pnpm tauri build --bundles nsis --config src-tauri/tauri.release.conf.json`.

## Rules

- Deletion has one gate: `Engine::clean`. Everything goes to the trash and into history; permanent deletion asks again.
- Interface strings are added to `tr.ts` and `en.ts` together; tests query the Turkish text.
- Controls are custom (not native-looking); motion stops under `prefers-reduced-motion`.
- Decisions and deferred work go into `docs/kararlar-ve-ertelenenler.md`.

## Support

Zeyra is free. If you find it useful:

<a href="https://buymeacoffee.com/vezironidev"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="44"></a>
