<div align="center">

<img src="assets/logo.png" alt="Numpad Arrow Logo" width="96">

# Numpad Arrow

**Lightweight Windows utility written in Rust that turns your Numpad into arrow keys.**

**English** · [Tiếng Việt](./README.vi.md)

[![Rust](https://img.shields.io/badge/Rust-Win32%20API-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?logo=windows&logoColor=white)](https://www.microsoft.com/windows)
[![Version](https://img.shields.io/badge/Version-1.0.0-2ea44f)](https://github.com/huyvu2512/numpad2arrow/releases/tag/v1.0.0)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](./LICENSE)

[![Stars](https://img.shields.io/github/stars/huyvu2512/numpad2arrow?style=flat-square&label=Stars&color=FFCC00)](https://github.com/huyvu2512/numpad2arrow/stargazers)
[![Forks](https://img.shields.io/github/forks/huyvu2512/numpad2arrow?style=flat-square&label=Forks&color=6e7681)](https://github.com/huyvu2512/numpad2arrow/forks)
[![Issues](https://img.shields.io/github/issues/huyvu2512/numpad2arrow?style=flat-square&label=Issues&color=f85149)](https://github.com/huyvu2512/numpad2arrow/issues)
[![Last Commit](https://img.shields.io/github/last-commit/huyvu2512/numpad2arrow?style=flat-square&label=Last%20Commit&color=3fb950)](https://github.com/huyvu2512/numpad2arrow/commits/main)
![Visitors](https://visitor-badge.laobi.icu/badge?page_id=huyvu2512.numpad2arrow&left_text=Visitors&left_color=6e7681&right_color=0284C7)

[Website](https://numpad.huyvu2512.io.vn/) · [Download Installer](https://github.com/huyvu2512/numpad2arrow/releases/latest/download/Numpad2Arrow.exe) · [Releases](https://github.com/huyvu2512/numpad2arrow/releases) · [Report Issue](https://github.com/huyvu2512/numpad2arrow/issues)

</div>

---

## Overview

**Numpad Arrow** is a lightweight **Rust** (Win32 API) utility that maps Numpad keys to standard arrow keys on Windows—ideal for keyboards without dedicated arrow keys or for one-handed navigation. Built by Huy Vũ ([@huyvu2512](https://github.com/huyvu2512) · [huyvu2512.io.vn](https://huyvu2512.io.vn/)).

<table>
  <tr>
    <td align="center" width="33%"><img src="assets/1.png" alt="Key Mapping" /></td>
    <td align="center" width="33%"><img src="assets/2.png" alt="Settings" /></td>
    <td align="center" width="33%"><img src="assets/3.png" alt="About" /></td>
  </tr>
</table>

<p align="center">
  <img src="assets/preview.png" alt="Website Preview" />
</p>

---

## Key Features

- **Native Rust & Win32** - Zero runtime dependencies, instant startup, and minimal background memory usage.
- **Quick System Tray Toggle** - Left-click the tray icon (or press `F9`) to switch between **Active ↔ Paused** with two distinct tray icons.
- **Clean 3-Tab Dark Control Panel** - Organized into `Arrow Keys`, `Settings`, and `About`, with crisp `PerMonitorV2` DPI scaling.
- **Click-to-Rebind** - Click any direction (`Up`, `Down`, `Left`, `Right`) or the toggle hotkey and press the key you want to assign; cancel with `Esc` or by clicking outside.
- **Quick Presets & Reset** - Switch between `8 - 5 - 4 - 6` (inverted-T) and `8 - 2 - 4 - 6` (traditional), with a one-click reset to defaults.
- **Lock Extra Numpad Keys & Auto NumLock Off** - Prevents accidental presses on unused Numpad keys and automatically turns off `NumLock` when active so `Shift + Numpad` combinations work reliably.
- **Auto-Detected 5 Languages** - Follows your Windows display language (`Tiếng Việt`, `English`, `日本語`, `한국어`, `中文`) with manual switching in Settings.
- **Elevated Autostart & Update Checker** - Supports running at Windows startup via Task Scheduler (no UAC prompt on boot) and checks GitHub Releases for updates.
- **In-App Bug Report & Feedback** - Submit reports or suggestions directly from the Control Panel without needing a GitHub account (creates a GitHub Issue via `api/report`).
- **Optional Registry `Scancode Map`** - Includes `enable_numpad_arrows.reg` and `restore_default.reg` for driver-level key remapping when apps block synthetic input.

---

## Default Key Mapping

| Numpad Key | Action | Notes |
| :--- | :--- | :--- |
| **Numpad 8** | Up (`Up Arrow`) | Customizable in Control Panel |
| **Numpad 5** | Down (`Down Arrow`) | Or switch preset to `Numpad 2` |
| **Numpad 4** | Left (`Left Arrow`) | Customizable in Control Panel |
| **Numpad 6** | Right (`Right Arrow`) | Customizable in Control Panel |
| **F9** | Quick Toggle | Global hotkey (customizable) |

---

## Installation & Usage

### Option 1: Install via `Numpad2Arrow.exe` (Recommended)

[![Download Numpad2Arrow.exe](https://img.shields.io/badge/DOWNLOAD-Numpad2Arrow.exe-2ea44f?style=for-the-badge)](https://github.com/huyvu2512/numpad2arrow/releases/latest/download/Numpad2Arrow.exe)

1. Download `Numpad2Arrow.exe` from the button above.
2. Run the installer (supports 5 languages; click the wrench icon at the bottom-left to change the install folder) and click **Install**.
3. **Numpad Arrow** opens its Control Panel automatically; click **`X`** to minimize it to the System Tray.
4. **Left-click** the tray icon (or press `F9`) to toggle on/off; **right-click** to open the menu or **Control Panel**.

> [!NOTE]
> If an application blocks `SendInput` synthetic keys, run `enable_numpad_arrows.reg` inside the install directory and **Restart** your PC (use `restore_default.reg` to revert).

### Option 2: Build from Source (Rust)

```bash
git clone https://github.com/huyvu2512/numpad2arrow.git
cd numpad2arrow
cargo build --release
```

The executable will be generated at `target/release/Numpad2Arrow.exe`.

---

## Configuration

All key bindings, hotkeys, language, and preferences are saved automatically at:

```text
%APPDATA%\numpad2arrow\config.ini
```

Your settings are preserved across updates.

---

## License

Licensed under the [GNU General Public License v3.0 (GPL-3.0)](./LICENSE).
