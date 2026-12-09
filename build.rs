fn main() {
    #[cfg(windows)]
    {
        let icon = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/brand/logo_lattice.ico");
        let icon = icon.to_string_lossy().replace('\\', "/");
        let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
        let rc = out.join("lattice.rc");
        std::fs::write(&rc, format!("1 ICON \"{icon}\"\n")).unwrap();
        let _ = embed_resource::compile(&rc, embed_resource::NONE);
    }
}
