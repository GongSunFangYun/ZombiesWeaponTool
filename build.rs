fn main() {
    let mut res = winres::WindowsResource::new();
    res.set("FileDescription", "ZombiesWeaponTool");
    res.set("ProductName", "ZombiesWeaponTool");
    res.set("ProductVersion", "1.3.0");
    res.set("FileVersion", "0.1.3.0");
    res.set("LegalCopyright", "© GongSunFangYun");
    res.set("CompanyName", "GongSunFangYun");
    res.set("OriginalFilename", "ZombiesWeaponTool.exe");
    res.set("InternalName", "ZombiesWeaponTool");
    res.set("Comments", "!?Zombies?!");

    res.set_language(0x0804);

    let icon = std::env::var("CARGO_MANIFEST_DIR")
        .map(std::path::PathBuf::from)
        .unwrap()
        .join("app.ico");
    res.set_icon(icon.to_str().unwrap());

    if let Err(e) = res.compile() {
        println!("cargo:warning=Failed to embed the data: {e}");
    }
}
