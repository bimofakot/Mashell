fn main() {
    // Paksa Cargo menjalankan ulang skrip ini bila ada file .slint atau aset resource yang berubah,
    // supaya `include_modules!` dan resource Windows tidak memakai hasil kompilasi lama.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=assets/mashell.ico");
    println!("cargo:rerun-if-changed=assets/mashell-64.png");
    slint_build::compile("ui/app.slint").expect("gagal mengompilasi file .slint");

    #[cfg(windows)]
    embed_windows_resource();
}

#[cfg(windows)]
fn embed_windows_resource() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/mashell.ico");
    res.set("FileDescription", "Mashell Desktop Ringan");
    res.set("ProductName", "Mashell");
    res.set("CompanyName", "Massbim Dev");
    res.set("LegalCopyright", "Copyright (C) 2026 massbimdev (GPL-3.0)");
    res.set("OriginalFilename", "mashell.exe");
    res.set("InternalName", "mashell");
    res.compile()
        .expect("gagal menyematkan resource Windows (ikon & VersionInfo)");
}
