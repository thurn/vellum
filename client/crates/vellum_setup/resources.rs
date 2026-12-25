// Compiles a Windows resource script (icon, manifest and version information) into the binary of
// the build script that includes this file: `vellum_setup`'s and `vellum_desktop`'s.

/// Compiles `script`, a path relative to the package, and links it into the package's binaries.
/// The icon and the manifest it names are the ones beside this file.
fn embed_windows_resources(script: &str) {
    for file in ["app.manifest", "app.ico"] {
        println!("cargo:rerun-if-changed=../vellum_setup/{file}");
    }
    println!("cargo:rerun-if-changed=../vellum_setup/resources.rs");
    println!("cargo:rerun-if-changed={script}");
    let target = |name: &str| std::env::var(name).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") != "windows" || target("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let resource = out.join("app.res");
    let status = resource_compiler()
        .arg("/fo")
        .arg(&resource)
        .arg(script)
        .status()
        .expect("run the resource compiler");
    assert!(status.success(), "could not compile {script}");
    println!("cargo:rustc-link-arg-bins={}", resource.display());
    println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
}

#[cfg(windows)]
fn resource_compiler() -> std::process::Command {
    let target = std::env::var("TARGET").expect("TARGET");
    cc::windows_registry::find(&target, "rc.exe")
        .unwrap_or_else(|| std::process::Command::new("rc.exe"))
}

#[cfg(not(windows))]
fn resource_compiler() -> std::process::Command {
    let mut llvm = std::process::Command::new("llvm-rc");
    llvm.arg("/no-preprocess");
    llvm
}
