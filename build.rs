fn main() {
    println!("cargo:rerun-if-changed=assets/logo.ico");
    println!("cargo:rerun-if-changed=assets/logo_off.ico");
    println!("cargo:rerun-if-changed=src/app.manifest");

    // Compile .rc resources when rc.exe (MSVC / GitHub Actions) or windres.exe is available
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/logo.ico");
    res.set_manifest_file("src/app.manifest");
    res.append_rc_content("2 ICON \"assets/logo_off.ico\"\n");
    if let Err(e) = res.compile() {
        println!("cargo:warning=Skipping winresource ({}); icons still loaded via include_bytes!.", e);
    }
}
