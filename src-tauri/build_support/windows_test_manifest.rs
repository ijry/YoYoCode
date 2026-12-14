/// Embed Common Controls v6 into Rust test executables.
///
/// Tauri's Windows runtime imports `comctl32.dll!TaskDialogIndirect`. Without
/// an application manifest, Windows loads the legacy Common Controls v5 DLL,
/// which does not export that symbol, and the test process exits before the
/// harness runs with `STATUS_ENTRYPOINT_NOT_FOUND` (0xc0000139). The desktop
/// binaries get a manifest from Tauri, but Cargo's generated test executables
/// do not. Link the same dependency manifest into every test target.
fn embed_windows_test_manifest() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    // Only desktop test binaries link the Windows UI stack. Server-only builds
    // stay independent of the resource compiler and Tauri's native runtime.
    if std::env::var_os("CARGO_FEATURE_TAURI_RUNTIME").is_none() {
        return;
    }

    // Keep this inline rather than compiling a resource file: rustc's Windows
    // linker consumes `/MANIFESTDEPENDENCY` for every target, including the
    // library unit-test executable that Cargo does not expose as a test target.
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg=/MANIFESTDEPENDENCY:type='win32' \
         name='Microsoft.Windows.Common-Controls' version='6.0.0.0' \
         processorArchitecture='*' publicKeyToken='6595b64144ccf1df' \
         language='*'"
    );
}
