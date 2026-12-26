//! Registering an install with Windows and removing it, in a folder and registry keys of the test's
//! own.

use windows_sys::Win32::System::Registry::{KEY_READ, RegOpenKeyExW, RegQueryValueExW};

use super::*;

fn read_reg_sz(subkey: &str, name: &str) -> Result<Option<String>, u32> {
    let subkey_w = wide_null(subkey);
    let mut hkey: HKEY = ptr::null_mut();
    // SAFETY: `subkey_w` is NUL-terminated UTF-16 and `hkey` is a valid out-pointer.
    let open = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            KEY_READ,
            &raw mut hkey,
        )
    };
    if open == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if open != ERROR_SUCCESS {
        return Err(open);
    }
    let name_w = wide_null(name);
    let mut value_type = 0u32;
    let mut byte_len = 0u32;
    // SAFETY: queries the required buffer size in bytes.
    let first = unsafe {
        RegQueryValueExW(
            hkey,
            name_w.as_ptr(),
            ptr::null(),
            &raw mut value_type,
            ptr::null_mut(),
            &raw mut byte_len,
        )
    };
    if first != ERROR_SUCCESS {
        unsafe { RegCloseKey(hkey) };
        return Err(first);
    }
    assert_eq!(value_type, REG_SZ);
    let mut buf = vec![0u16; (byte_len as usize).div_ceil(2)];
    // SAFETY: `buf` has at least `byte_len` bytes.
    let second = unsafe {
        RegQueryValueExW(
            hkey,
            name_w.as_ptr(),
            ptr::null(),
            &raw mut value_type,
            buf.as_mut_ptr().cast::<u8>(),
            &raw mut byte_len,
        )
    };
    unsafe { RegCloseKey(hkey) };
    if second != ERROR_SUCCESS {
        return Err(second);
    }
    let words = (byte_len as usize) / 2;
    let slice = &buf[..words];
    let trimmed = slice.strip_suffix(&[0]).unwrap_or(slice);
    Ok(Some(String::from_utf16_lossy(trimmed)))
}

#[test]
fn an_install_is_registered_and_uninstalling_it_keeps_the_players_data() {
    let scratch = std::env::temp_dir().join(format!("vellum-setup-{}", std::process::id()));
    let id = std::process::id();
    let paths = InstallPaths {
        install_dir: scratch.join("Programs").join("Vellum"),
        shortcut: scratch.join("StartMenu").join("Vellum.lnk"),
        uninstall_subkey: format!("{UNINSTALL_SUBKEY}Test-{id}"),
        scheme_subkey: format!("{SCHEME_SUBKEY}-test-{id}"),
    };
    let data = scratch.join("com.playvellum");
    let update = data.join("update");
    fs::create_dir_all(&paths.install_dir).unwrap();
    fs::create_dir_all(update.join("versions")).unwrap();
    fs::write(paths.host(), b"host").unwrap();
    fs::write(data.join("settings.json"), b"{}").unwrap();

    register(&paths, "50").unwrap();
    let link = fs::read(&paths.shortcut).unwrap();
    assert_eq!(link[..4], [0x4c, 0, 0, 0], "not a shell link");
    let host = paths.host().display().to_string();
    let read = |name: &str| read_reg_sz(&paths.uninstall_subkey, name).unwrap();
    assert_eq!(read("DisplayName").as_deref(), Some("Vellum"));
    assert_eq!(read("DisplayVersion").as_deref(), Some("50"));
    assert_eq!(read("DisplayIcon"), Some(host.clone()));
    assert_eq!(read("Publisher").as_deref(), Some("Vellum"));
    assert_eq!(
        read("UninstallString"),
        Some(format!("\"{host}\" --uninstall"))
    );
    assert_eq!(
        read("QuietUninstallString"),
        Some(format!("\"{host}\" --uninstall --silent"))
    );
    let open = format!("{}\\shell\\open\\command", paths.scheme_subkey);
    assert_eq!(
        read_reg_sz(&open, "").unwrap(),
        Some(format!("\"{host}\" \"%1\""))
    );

    uninstall(&paths, &update, None).unwrap();
    assert!(!update.exists() && !paths.install_dir.exists() && !paths.shortcut.exists());
    assert_eq!(
        read_reg_sz(&paths.uninstall_subkey, "DisplayName").unwrap(),
        None
    );
    assert_eq!(read_reg_sz(&open, "").unwrap(), None);
    assert!(data.join("settings.json").exists());
    fs::remove_dir_all(&scratch).unwrap();
}
