//! Build-time compatibility versions for modules enabled in the rules registry.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Export one version per mode, that of its module, to the generated registry. Each pair is a
/// mode id and its module's id. Keep build output and paths outside the module out of the
/// fingerprint.
pub fn mode_fingerprints(modes: &[(&str, &str)]) {
    let root = super::manifest_dir().join("../..");
    println!("cargo:rerun-if-changed=build.rs");
    for (mode, module) in modes {
        let module = root.join(module);
        println!("cargo:rerun-if-changed={}", module.display());
        let value = fingerprint(&module)
            .unwrap_or_else(|error| panic!("fingerprint {}: {error}", module.display()));
        println!("cargo:rustc-env=VELLUM_MODULE_{mode}={value:032x}");
    }
}

fn fingerprint(root: &Path) -> io::Result<u128> {
    let mut paths = Vec::new();
    inputs(root, &mut paths)?;
    paths.sort_unstable();
    let mut hash = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d_u128;
    for path in paths {
        let name = path.strip_prefix(root).expect("module relative path");
        let name = name
            .to_str()
            .expect("UTF-8 module input")
            .replace('\\', "/");
        let content = fs::read(&path)?;
        // Frame paths and contents separately so file boundaries affect the version.
        for bytes in [name.as_bytes(), &content] {
            for byte in (bytes.len() as u64)
                .to_le_bytes()
                .into_iter()
                .chain(bytes.iter().copied())
            {
                hash = (hash ^ u128::from(byte))
                    .wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
            }
        }
    }
    Ok(hash)
}

fn inputs(dir: &Path, paths: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() && entry.file_name() != "target" {
            inputs(&entry.path(), paths)?;
        } else if kind.is_file() {
            paths.push(entry.path());
        }
    }
    Ok(())
}
