fn main() {
    println!("cargo:rerun-if-changed=assets/rio.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // The encryption library asks the system for random numbers.
        println!("cargo:rustc-link-arg=-lbcrypt");
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("assets/rio.ico", "1").set("ProductName", "Rio").set("FileDescription", "Rio");
        res.set("CompanyName", "Gustavo Coimbra").set("LegalCopyright", "Gustavo Coimbra").set("OriginalFilename", "rio.exe").set("InternalName", "rio");
        res.set("Comments", "https://github.com/gustavocoimbradev/rio-lang");
        res.compile().expect("could not add the icon to the program");
    }
}
