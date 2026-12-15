# Installation and removal

## Supported platforms

| Platform | Release files | Installer |
| --- | --- | --- |
| Windows 10/11, x64 | Portable EXE, ZIP | `calculator-v<VERSION>-windows-x86_64-setup.exe`, `install.ps1` |
| Windows 11, ARM64 | Portable EXE, ZIP | `calculator-v<VERSION>-windows-aarch64-setup.exe`, `install.ps1` |
| Linux, x64 (glibc 2.35+, e.g. Ubuntu 22.04, Debian 12, Fedora 36 or newer) | `calculator-linux-x86_64`, tar.gz | `install.sh` |
| Linux, ARM64 (glibc 2.35+, e.g. Raspberry Pi OS 64-bit bookworm) | `calculator-linux-aarch64`, tar.gz | `install.sh` |
| macOS 11+, Apple silicon | `calculator-macos-aarch64`, tar.gz with `Calculator.app` | `install.sh` |
| macOS 11+, Intel | `calculator-macos-x86_64`, tar.gz with `Calculator.app` | `install.sh` |

GPUI uses Direct3D 11 on Windows, Vulkan on Linux, and Metal on macOS. Linux
needs an X11 or Wayland desktop and a Vulkan-capable driver. Running Calculator
needs no Rust toolchain, and the installers
need no administrator access. The installers pick the build for the machine's
own architecture. ARM64 builds start with 0.7.0: asked for an older version,
`install.ps1` installs the x64 build, which Windows 11 on ARM runs through
emulation, and `install.sh` stops with a message. Other systems (BSD, 32-bit)
can build from source with `cargo build --release --locked`.

## Windows Setup

Download the setup EXE for your architecture from a 0.9.0 or newer release.
Compare its SHA-256 hash with `SHA256SUMS`, then open it. Setup works offline
and installs for your Windows account. It registers Calculator in **Installed
apps** and offers Start menu, desktop and PATH options.

The default folder is `%LOCALAPPDATA%\Programs\Calculator`. Selecting the folder
of a PowerShell installation lets Setup adopt it. To remove Calculator, use
**Settings → Apps → Installed apps → Calculator → Uninstall**.

For unattended installation, run the setup EXE with
`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`. Use `/TASKS="startmenu,userpath"`
to select those two tasks.

## Windows PowerShell

Inspect and run `install.ps1` using Windows PowerShell 5.1+ or PowerShell 7+.

```powershell
& .\install.ps1
& .\install.ps1 -Version 0.8.0
& .\install.ps1 -InstallDir "$env:LOCALAPPDATA\Tools\Calculator"
& .\install.ps1 -NoPath -NoShortcut
```

Default: `%LOCALAPPDATA%\Programs\Calculator\bin\calculator.exe`. The installer pins
one release tag, downloads the binary, uninstaller and manifest, checks SHA-256
and `--version`, then replaces the binary. Download, checksum or version
failures leave an existing installation unchanged. Close the app before
rerunning the installer; the app updater handles replacement while running.

Full PATH entries are compared, so repeated installs do not add duplicates.
The user and current process PATH are updated and Explorer is notified. A child
PowerShell process cannot modify its parent's environment; open a new terminal.
`-NoPath` and `-NoShortcut` skip those integrations.

Offline: download `calculator-windows-x86_64.exe` (or `-aarch64.exe` on ARM64), `uninstall.ps1` and
`SHA256SUMS` from the same release, then run
`& .\install.ps1 -FromDirectory C:\Downloads\Calculator -Version 0.8.0`.

Uninstall with `& "$env:LOCALAPPDATA\Programs\Calculator\uninstall.ps1"` (or the
`uninstall.ps1` of a custom installation). Only owned files, the exact PATH
entry and the owned shortcut are removed.

## Linux and macOS

Download and inspect the installer, then run it with `sh`:

```sh
curl -fsSLO https://raw.githubusercontent.com/devDocs404/Calculator/main/install.sh
# Review install.sh before running it.
sh install.sh
calculator
```

| Option | Effect |
| --- | --- |
| `--version 0.8.0` | Install a specific release instead of the latest |
| `--install-dir DIR` | Program folder (default `~/.local/opt/calculator`) |
| `--bin-dir DIR` | Folder for the `calculator` command link (default `~/.local/bin`) |
| `--from-directory DIR` | Offline install from downloaded files; needs `--version` |
| `--no-link` | Skip the command link |
| `--no-desktop` | Skip the menu entry (Linux) or `~/Applications/Calculator.app` (macOS) |

The installer picks the binary for your system, downloads it with `uninstall.sh`
and `SHA256SUMS` from one release, checks the SHA-256 and the binary's
`--version`, and only then replaces `~/.local/opt/calculator/bin/calculator`
atomically. It links `~/.local/bin/calculator` to it, and adds a menu entry with
an icon on Linux or a small `Calculator.app` launcher in `~/Applications` on
macOS. It never edits shell startup files: if `~/.local/bin` is not on your
PATH it says so, and you can add it yourself.

Offline: download `calculator-<platform>`, `uninstall.sh` and `SHA256SUMS` from the
same release and run `sh install.sh --from-directory ~/Downloads --version 0.8.0`.

Uninstall with `sh ~/.local/opt/calculator/uninstall.sh`. It checks the
installation marker, removes the program, its rollback copy and only the link,
menu entry or app the installer recorded, and deletes folders only when empty.

### Portable use and Calculator.app

The tar.gz contains the `calculator` binary, documentation and both scripts; on
macOS it also contains `Calculator.app`, which you can drag to Applications.
Compare `sha256sum` (Linux) or `shasum -a 256` (macOS) with `SHA256SUMS` first.

The binaries are not signed. Files fetched by `install.sh` or the updater are
not quarantined, but macOS Gatekeeper blocks a browser-downloaded app the first
time: Control-click `Calculator.app` and choose **Open**, or run
`xattr -dr com.apple.quarantine Calculator.app` after checking the checksum.

## Where data is kept

History, memory, settings and your formulas are stored separately from the
program and survive updates and uninstalling:

| Platform | State file |
| --- | --- |
| Windows | `%APPDATA%\Calculator\data\app.ron` |
| Linux | `~/.local/share/calculator/app.ron` |
| macOS | `~/Library/Application Support/Calculator/app.ron` |

## Troubleshooting

- **Scripts blocked (Windows):** inspect the script and follow your local
  policy. If permitted, use `Unblock-File .\install.ps1` or
  `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1`.
- **Command not found:** open a new terminal. On Linux/macOS add
  `~/.local/bin` to PATH, or run `~/.local/opt/calculator/bin/calculator` directly.
- **Linux window does not open:** make sure your Vulkan driver and the
  XKB runtime libraries are installed. On Debian and Ubuntu the runtime
  packages are `libxkbcommon0` and `libxkbcommon-x11-0`.
- **File in use (Windows):** close other app windows and retry.
- **Checksum mismatch:** never bypass verification; fetch all files from the
  same release again and report a reproducible mismatch.
