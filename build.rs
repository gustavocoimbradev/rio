fn main() {
    // The apps have a window of their own on Windows, and on Linux when rio is built for it.
    println!("cargo:rustc-check-cfg=cfg(window)");
    let system = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if system == "windows" || (system == "linux" && std::env::var_os("CARGO_FEATURE_WINDOW").is_some()) {
        println!("cargo:rustc-cfg=window");
    }
    // The page that apps for the web are made of, which site/build.py makes. Without it, rio only makes programs.
    println!("cargo:rerun-if-changed=target/web/page.html");
    let page = std::fs::read("target/web/page.html").unwrap_or_default();
    if page.is_empty() {
        println!("cargo:warning=target/web/page.html is missing, so this rio can't export for the web. Run site/build.py first.");
    }
    let to = std::path::Path::new(&std::env::var("OUT_DIR").expect("cargo says where")).join("page.html");
    std::fs::write(to, page).expect("could not write the page");
    println!("cargo:rerun-if-changed=assets/rio.ico");
    if system == "windows" {
        // The encryption library asks the system for random numbers.
        println!("cargo:rustc-link-arg=-lbcrypt");
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("assets/rio.ico", "1").set("ProductName", "rio").set("FileDescription", "rio");
        res.set("CompanyName", "Gustavo Coimbra").set("LegalCopyright", "Gustavo Coimbra").set("OriginalFilename", "rio.exe").set("InternalName", "rio");
        res.set("Comments", "https://github.com/gustavocoimbradev/rio");
        res.compile().expect("could not add the icon to the program");
    }
}
