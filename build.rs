//! Põe o ícone e a descrição no executável do Windows.
fn main() {
    println!("cargo:rerun-if-changed=ui/icone.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // Carrega o programa inteiro na memória ao abrir de um disco removível, para
    // um mau contato no pendrive não o derrubar.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/SWAPRUN:CD");
    }
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("ui/icone.ico")
        .set("ProductName", "Pandora")
        .set("FileDescription", "Pandora")
        .set("LegalCopyright", "Licença Apache 2.0")
        .compile()
        .expect("o rc.exe do SDK do Windows não conseguiu gravar o ícone");
}
