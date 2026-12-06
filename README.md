# Hermes Bot

A native desktop app for chatting with Hermes bots on remote Hermes servers.
It runs on Linux, macOS, and Windows. On Linux it fits in on Omarchy, where
it can follow the live Omarchy theme. Rust core, GPUI interface. See
[PLAN.md](PLAN.md) for scope and milestones.

<p align="center">
  <img src="docs/screenshots/chat_conversation.png" alt="Hermes Bot chatting on the dark theme" width="720">
</p>

<p align="center">
  <img src="docs/screenshots/chat_empty.png" alt="Empty chat greeting" width="360">
  &nbsp;
  <img src="docs/screenshots/chat_light.png" alt="Hermes Bot on the light theme" width="360">
</p>

## Develop

```sh
bin/build                 # release binary into <target dir>/release/hermes-bot
bin/test                  # cargo test

bin/build-for-archlinux   # pacman package under pkgbuild/
bin/build-for-appimage    # portable AppImage in dist/ (curl/wget; Vulkan/GPU from host)
bin/build-for-macos       # .app + binary in macos-dist/ (must run on macOS)

bin/install-for-archlinux # build and install the pacman package (launcher)
bin/install-for-appimage  # build AppImage and install to ~/.local/bin/hermes-bot
bin/install-for-macos     # build and install to ~/Applications + ~/bin (must run on macOS)
```

Needs `rust`.

Regenerate the screenshots above with:

```sh
cargo run --bin pr_screenshots --features devtools -- readme docs/screenshots
```

### Linux

At run time: Vulkan (`vulkan-icd-loader` and a driver), `libxkbcommon`,
`wayland` (or X11), `fontconfig`.

Optional, used when present:
- a Secret Service keyring (GNOME Keyring, KWallet, KeePassXC). Bearer tokens
  are stored there, not in `servers.json`. On startup any legacy plain
  `tokens.json` is moved into the keyring and removed. Without a keyring,
  sign-ins last until the app quits;
- `xdg-desktop-portal` with a backend for the file chooser, or `zenity` /
  `kdialog`; files can always be dropped or pasted into the chat.

Settings live in `~/.config/hermes-bot` and the media cache in
`~/.cache/hermes-bot` (or `$XDG_CONFIG_HOME` / `$XDG_CACHE_HOME` when set).

### macOS

```sh
bin/build-for-macos
bin/install-for-macos
```

Sign-ins go to the login Keychain; settings live in `~/.config/hermes-bot`
and the media cache in `~/.cache/hermes-bot`. File pickers use the native
NSOpenPanel (files can also be dropped or pasted). Cmd+W closes the window,
Cmd+Q quits.

### Windows

```powershell
cargo test
bin\build-for-windows.ps1    # portable zip in dist/, unpacked app in windows-dist/
bin\install-for-windows.ps1  # build and install to %LOCALAPPDATA%\Programs + Start Menu
```

Windows needs Rust with the MSVC toolchain (Visual Studio Build Tools with
"Desktop development with C++"). Sign-ins go to the Windows Credential
Manager; settings live in `%APPDATA%\hermes-bot` and the media cache in
`%LOCALAPPDATA%\hermes-bot` (`XDG_*` still wins when set). File pickers use
the common item dialog. Ctrl+W closes the window, Ctrl+Q or Alt+F4 quits.

## Themes

Built-in dark and light themes, or *Match system* to follow the desktop's
light/dark setting. On Omarchy the live Omarchy theme is the default and stays
one of the choices. Pick one from the server menu (*Theme…*) or with
`/skin dark|light|system|omarchy`.

Under Hyprland the corners follow its rounding. Where the compositor leaves
window decorations to apps (GNOME on Wayland), the window draws its own title
bar; `HERMES_BOT_DECORATIONS=client` asks for it elsewhere too.
