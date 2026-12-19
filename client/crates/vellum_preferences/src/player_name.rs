//! The name the operating system knows the player by, which fills the name field of the
//! player's own seat in a room until the player saves one.

/// The player's name from the system: their first name when the full name has several words, else
/// the whole name. `None` when the platform has no API wired here or reports nothing.
///
/// macOS, Windows and Linux give the account's full name. iOS and Android give `None`, because
/// their device names need a permission prompt or are not the player's name.
#[must_use]
pub fn system_player_name() -> Option<String> {
    platform::full_name().and_then(|full| first_name(&full))
}

/// The first word of `full` when it has more than one, else `full` itself, and `None` when it
/// is blank. A single word is a name already; several words are a first name followed by the rest.
fn first_name(full: &str) -> Option<String> {
    full.split_whitespace().next().map(str::to_owned)
}

#[cfg(target_os = "macos")]
mod platform {
    #[expect(
        clippy::unnecessary_wraps,
        reason = "every platform's `full_name` returns `Option`, and other platforms can fail"
    )]
    pub(super) fn full_name() -> Option<String> {
        Some(objc2_foundation::NSFullUserName().to_string())
    }
}

#[cfg(target_os = "linux")]
mod platform {
    /// The account's real name from `/etc/passwd`, the first comma-separated part of the GECOS
    /// field, for the user named by `USER` or `LOGNAME`.
    pub(super) fn full_name() -> Option<String> {
        let user = std::env::var("USER")
            .or_else(|_| std::env::var("LOGNAME"))
            .ok()?;
        let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
        gecos_name(&passwd, &user)
    }

    pub(super) fn gecos_name(passwd: &str, user: &str) -> Option<String> {
        let line = passwd
            .lines()
            .find(|line| line.split(':').next() == Some(user))?;
        // name:password:uid:gid:gecos:home:shell
        let gecos = line.split(':').nth(4)?;
        Some(gecos.split(',').next()?.to_owned()).filter(|name| !name.is_empty())
    }
}

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};

    #[expect(
        unsafe_code,
        reason = "GetUserNameExW writes into a caller-owned UTF-16 buffer"
    )]
    pub(super) fn full_name() -> Option<String> {
        let mut buffer = [0u16; 256];
        #[expect(clippy::cast_possible_truncation)]
        let mut size = buffer.len() as u32;
        // SAFETY: `buffer` is writable for `size` `u16` elements, and `size` is updated to the
        // number of characters written, excluding the terminating NUL.
        let ok = unsafe { GetUserNameExW(NameDisplay, buffer.as_mut_ptr(), &raw mut size) };
        if ok == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buffer[..size as usize]))
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod platform {
    pub(super) fn full_name() -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::first_name;

    #[test]
    fn takes_the_first_word_of_a_full_name() {
        assert_eq!(first_name("Ada Lovelace").as_deref(), Some("Ada"));
        assert_eq!(first_name("  Ada  ").as_deref(), Some("Ada"));
        assert_eq!(first_name("   "), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_the_gecos_name_of_the_user() {
        let passwd =
            "root:x:0:0:root:/root:/bin/bash\nada:x:1000:1000:Ada Lovelace,,,:/home/ada:/bin/sh\n";
        assert_eq!(
            super::platform::gecos_name(passwd, "ada").as_deref(),
            Some("Ada Lovelace")
        );
        assert_eq!(super::platform::gecos_name(passwd, "bob"), None);
    }
}
