# rusty (Windows x64, preview)
Native Rust host using the Microsoft Edge WebView2 Runtime. The chrome uses the original Rusty palette and skyline, with isolated local UI and standalone browsing WebViews. Supports Windows 10/11 x64 with WebView2 installed.
- Tabs, drag reorder, address/search, home, bookmarks, persistent WebView2 cookies, browser accelerators, zoom, downloads (progress/cancel/open).
- RU/EN settings and GitHub update channel (Windows-only compatibility mirror of the common release): the app checks on start and every six hours, plus manual check. New executable SHA-256 is validated and installed only after the user selects install and the process releases its executable; starting with 0.6.2, the update worker automatically launches the new version. Keep the executable in a writable folder.
- Windows preview uses a browser-local HTTP CONNECT proxy setting; Zapret's Linux tpws binary is not portable, and the user's Windows WinDivert package can affect the whole OS. It is not bundled or silently elevated/launched. No claim that this preview duplicates Zapret behavior.
- WebView2 is not WebKitGTK: performance, website playback and appearance may differ. Test with actual Windows 10 and Windows 11 devices before marking stable. Linux and Windows are published together in one stable release; the former Windows-only prerelease remains a compatibility mirror.
- `cargo test` exercises address conversion, manifest parsing and proxy validation. CI launches the actual executable and opens a local test page with WebView2.

The executable embeds the original Linux Rusty icon as native Windows resources, includes version metadata, and sets title-bar/taskbar icons. CI checks the PE resource group and exercises the updater replacement and restart using a disposable executable.

## Appearance 0.6.3
Settings → Appearance contains the theme accent (color picker, hex and presets), local new-tab wallpaper file picker and default reset. Only a browser-local, normalized image is stored in the user's Rusty profile. The image is never sent to any server. The renderer hides the standard landscape and sun when custom wallpaper is active; a subtle contrast overlay keeps the controls legible. The HTML UI test verifies actual file selection and generated data URL, accent styling, wallpaper visibility and reset; native unit tests cover profile persistence.

Version 0.6.4: toolbar key button opens the encrypted local vault. The private UI WebView2 has autofill/password saving and devtools disabled; browser tabs do not receive vault IPC. See ../vault/README.md for the format and caveats.
