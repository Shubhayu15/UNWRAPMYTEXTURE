fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/icon.ico");
        r.set("ProductName", "UNWRAPMYTEXTURE");
        r.set("FileDescription", "UNWRAPMYTEXTURE");
        if let Err(e) = r.compile() {
            println!("cargo:warning=exe icon not embedded: {e}");
        }
    }
}
