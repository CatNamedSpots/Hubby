fn main() {
    println!("cargo:rerun-if-changed=../dist");
    for asset in ["../dist/index.html", "../dist/app.js"] {
        assert!(
            std::path::Path::new(asset).is_file(),
            "Missing {asset}. Run npm run build before packaging Hubby."
        );
    }
    tauri_build::build();
}
