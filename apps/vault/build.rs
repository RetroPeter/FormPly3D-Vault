//! Windows: the program icon and the version details in the .exe.

fn main() {
    println!("cargo:rerun-if-changed=assets/formply3d-vault.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    if !cfg!(windows) {
        res.set_windres_path("x86_64-w64-mingw32-windres");
        res.set_ar_path("x86_64-w64-mingw32-ar");
    }
    res.set_icon("assets/formply3d-vault.ico")
        .set("ProductName", "FormPly3D Vault")
        .set("FileDescription", "FormPly3D Vault – Bibliothek für 3D-Druck-Dateien")
        .set("CompanyName", "Peter Schäfer (RetroPeter)")
        .set("LegalCopyright", "© 2026 Peter Schäfer (RetroPeter), GNU AGPL v3 oder später")
        .set("OriginalFilename", "FormPly3D-Vault.exe");
    if let Err(e) = res.compile() {
        println!("cargo:warning=Windows-Ressourcen nicht eingebunden: {e}");
    }
}
