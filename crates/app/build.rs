const MANIFEST: &str = r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
<supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
</application></compatibility>
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo>
</assembly>"#;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/pitterpat.ico");
    bundle_page();
    let target = |key: &str| std::env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") != "windows" {
        return;
    }
    let mut details = winresource::WindowsResource::new();
    details
        .set_icon("../../assets/pitterpat.ico")
        .set_manifest(MANIFEST)
        .set("ProductName", "Desktop Freeloaders")
        .set("FileDescription", "Desktop Freeloaders, a small animal that follows your cursor")
        .set("CompanyName", "Pitterpat, open source")
        .set("InternalName", "pitterpat")
        .set("OriginalFilename", "pitterpat.exe")
        .set("LegalCopyright", "Free software under the GNU GPL, version 3")
        .set("Comments", "https://github.com/RephlexZero/pitterpat");
    let done = details.compile();
    if target("CARGO_CFG_TARGET_ENV") == "msvc" {
        done.expect("the program's name, version and icon");
    }
}

fn bundle_page() {
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    for path in
        ["crates/web", "assets/gaits", "assets/card.png", "assets/icon.png", "Cargo.lock", "crates/core"]
    {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let dist = out.join("site");
    let _ = std::fs::remove_dir_all(&dist);
    let mut path = std::env::var("PATH").unwrap_or_default();
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let local = std::path::PathBuf::from(home).join(".local/bin");
        path = format!("{}{}{path}", local.display(), if cfg!(windows) { ";" } else { ":" });
    }
    let status = std::process::Command::new("trunk")
        .args(["build", "--config", "Trunk.toml", "--dist"])
        .arg(&dist)
        .current_dir(root.join("crates/web"))
        .env("PATH", &path)
        .env("CARGO_TARGET_DIR", out.join("wasm"))
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("CARGO_BUILD_RUSTFLAGS")
        .status()
        .expect("trunk builds the settings page");
    assert!(status.success(), "trunk builds the settings page");
    let mut files = Vec::new();
    collect(&dist, &dist, &mut files);
    files.sort();
    assert!(files.iter().any(|(name, _)| name == "index.html"), "the settings page is in the build");
    let mut generated = String::from(
        "pub fn page_file(path: &str) -> Option<(&'static str, &'static [u8])> {\n    match path {\n",
    );
    for (name, full) in &files {
        generated += &format!("        {name:?} => Some(({}, include_bytes!({full:?}))),\n", kind(name));
    }
    generated += "        _ => None,\n    }\n}\n";
    generated += "#[cfg(test)]\npub fn page_names() -> &'static [&'static str] {\n    &[\n";
    for (name, _) in &files {
        generated += &format!("        {name:?},\n");
    }
    generated += "    ]\n}\n";
    std::fs::write(out.join("page_files.rs"), generated).unwrap();
}

fn collect(root: &std::path::Path, dir: &std::path::Path, files: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, files);
        } else {
            let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            files.push((name, path.to_string_lossy().into_owned()));
        }
    }
}

fn kind(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or_default() {
        "html" => "\"text/html; charset=utf-8\"",
        "css" => "\"text/css; charset=utf-8\"",
        "js" => "\"text/javascript; charset=utf-8\"",
        "wasm" => "\"application/wasm\"",
        "woff2" => "\"font/woff2\"",
        "png" => "\"image/png\"",
        "txt" => "\"text/plain; charset=utf-8\"",
        _ => "\"application/octet-stream\"",
    }
}
