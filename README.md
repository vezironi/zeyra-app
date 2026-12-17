<p align="center">
  <img src="docs/readme/icon.png" width="112" height="112" alt="Zeyra icon">
</p>

<h1 align="center">Zeyra</h1>

<p align="center">
  <b>Computer care for Windows and Linux.</b><br>
  Free up space, understand your computer and remove what you don't need, safely.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 | 11">
  <img src="https://img.shields.io/badge/Linux-deb%20%7C%20rpm%20%7C%20AppImage-FCC624?logo=linux&logoColor=black" alt="Linux: deb | rpm | AppImage">
  <img src="https://img.shields.io/badge/version-0.1.0-4C8DFF" alt="Version 0.1.0">
  <img src="https://img.shields.io/badge/languages-English%20%7C%20T%C3%BCrk%C3%A7e-6E7681" alt="English | Türkçe">
  <br>
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-core-000000?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/React-UI-61DAFB?logo=react&logoColor=black" alt="React">
  <a href="https://buymeacoffee.com/vezironidev"><img src="https://img.shields.io/badge/Buy%20me%20a%20coffee-FFDD00?logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">
  <img src="docs/readme/home.png" width="860" alt="Zeyra home screen">
</p>

---

## What it does

| Tool | What it's for |
|---|---|
| **Home** | Disks, memory, security and alerts at a glance. |
| **Smart Care** | Scans caches, disks and duplicates with one button and moves the safe items to the trash with one confirmation. |
| **Cleanup** | App and browser caches, temporary files, package caches (npm, pip, cargo, apt/dnf), project build leftovers. |
| **Large Files** | Big files split by disk, with type and size filters. |
| **Duplicates** | Files with exactly the same content; you choose which copy stays. |
| **Disk Map** | Shows how much space each folder takes as a treemap. |
| **Computer Health** | Memory, processor, the programs using the most, and startup items you can turn on or off. |
| **Apps** | Installed apps; uninstall with the app's own uninstaller, then clean up the folders it left behind. |
| **Protection & Privacy** | Antivirus and firewall status (read-only); browser history and cookies. |
| **History** | Everything Zeyra moved, with undo. |

The interface is in English and Turkish, with light, dark and system themes.

<table>
  <tr>
    <td><img src="docs/readme/smart-care.png" alt="Smart Care"></td>
    <td><img src="docs/readme/disk-map.png" alt="Disk Map"></td>
  </tr>
  <tr>
    <td align="center"><b>Smart Care</b></td>
    <td align="center"><b>Disk Map</b></td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/readme/apps.png" alt="Apps"></td>
  </tr>
  <tr>
    <td colspan="2" align="center"><b>Apps</b></td>
  </tr>
</table>

## Safety first

- **Nothing is deleted permanently.** Everything goes to the Recycle Bin (Trash on Linux) and can be undone from History.
- **Nothing is moved without asking.** Scanning only reads; before anything moves you see what goes and which disk it is on.
- **System files, your personal folders themselves and private places such as `.ssh` are never touched.**
- **Files of a running program are not moved.** If the browser is open, its history and cookies wait.
- **Folders to leave alone:** a folder you add under Settings (for example your backup disk) is never moved by any tool.
- **Uninstalling** uses the app's own uninstaller and cannot be undone; Zeyra asks first.

## Download

Releases are on the [GitHub Releases](https://github.com/vezironi/zeyra-app/releases) page.

| System | File |
|---|---|
| Windows 10 / 11 | `Zeyra_x.y.z_x64-setup.exe` |
| Ubuntu, Debian | `Zeyra_x.y.z_amd64.deb` |
| Fedora, openSUSE | `Zeyra-x.y.z-1.x86_64.rpm` |
| Other Linux | `Zeyra_x.y.z_amd64.AppImage` |

On first launch Zeyra explains what it does and what it doesn't.

## FAQ

**What if Zeyra removes something by mistake?**
It doesn't delete, it moves. Bring it back from History, or with **Undo** in the notice that appears right after a move.

**What about files on my backup disk?**
Large Files and Duplicates show each disk separately, and the confirmation tells you when a selected file is not on
your main disk. To protect the disk completely, add it under Settings > Folders to leave alone.

**Why don't the leftovers of an app I uninstalled show up right away?**
Zeyra waits a few seconds so the uninstaller can finish; what remains is then offered for review.

## Support

Zeyra is free. If you find it useful, you can buy me a coffee:

<a href="https://buymeacoffee.com/vezironidev"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="48"></a>

Bugs and ideas: [Issues](https://github.com/vezironi/zeyra-app/issues)
