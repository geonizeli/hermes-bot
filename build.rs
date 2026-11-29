//! On Windows, embeds the app icon and version info into hermes-bot.exe so
//! Explorer, the taskbar and Alt+Tab show the Hermes Bot icon.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=pkgbuild/hermes-bot.ico");
    #[cfg(target_os = "windows")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("pkgbuild/hermes-bot.ico")
            .set("ProductName", "Hermes Bot")
            .set("FileDescription", "Hermes Bot");
        if let Err(e) = res.compile() {
            println!("cargo:warning=couldn't embed the Windows icon: {e}");
        }
    }
}
