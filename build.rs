fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        if std::path::Path::new("assets/icon.ico").exists() {
            res.set_icon("assets/icon.ico");
        }
        res.set("ProductName", "HomePod for Windows");
        res.set(
            "FileDescription",
            "Wireless Windows system audio streamer for AirPlay/RAOP speakers",
        );
        res.set(
            "LegalCopyright",
            "MIT License — Not affiliated with Apple Inc.",
        );
        if let Err(err) = res.compile() {
            println!("cargo:warning=Failed to embed Windows version resource: {err}");
        }
    }
}
