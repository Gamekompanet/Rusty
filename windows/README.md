# rusty (Windows x64, preview)
Native Rust host using the Microsoft Edge WebView2 Runtime. The chrome uses the original Rusty palette and skyline, with isolated local UI and standalone browsing WebViews. Supports Windows 10/11 x64 with WebView2 installed.
- Tabs, drag reorder, address/search, home, bookmarks, persistent WebView2 cookies, browser accelerators, zoom, downloads (progress/cancel/open).
- RU/EN settings and separate GitHub update channel: the app checks on start and every six hours, plus manual check. New executable SHA-256 is validated and installed only after the user selects install and the process releases its executable. Keep the executable in a writable folder.
- Windows preview uses a browser-local HTTP CONNECT proxy setting; Zapret's Linux tpws binary is not portable, and the user's Windows WinDivert package can affect the whole OS. It is not bundled or silently elevated/launched. No claim that this preview duplicates Zapret behavior.
- WebView2 is not WebKitGTK: performance, website playback and appearance may differ. Test with actual Windows 10 and Windows 11 devices before marking stable. The Linux package and stable release channel are unchanged.
- `cargo test` exercises address conversion, manifest parsing and proxy validation. CI launches the actual executable and opens a local test page with WebView2.
