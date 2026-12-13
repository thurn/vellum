//! A raw verification command can replace a Nextest binary after Cargo has
//! released its own lock. Take the same writer lock as managed builds before
//! requesting cores and keep it until every child of the verification exits.

use std::fs::{File, TryLockError};
use std::io;
use std::path::Path;
use std::time::Duration;

use crate::steps;

pub(super) fn writer(
    directory: &Path,
    args: &[String],
    tree: Option<&ignite_core::ids::TreeId>,
) -> io::Result<Option<File>> {
    let Some(tree) = tree.filter(|_| invokes_cargo(args)) else {
        return Ok(None);
    };
    let activity = steps::current();
    let registered = activity.as_ref().and_then(|a| a.work().tree_path);
    let Some(path) = registered.as_deref().or_else(|| {
        directory
            .ancestors()
            .find(|dir| dir.file_name().is_some_and(|name| name == tree.as_str()))
    }) else {
        return Err(io::Error::other(format!("cannot locate build tree {tree}")));
    };
    let gone = crate::server::caller_probe();
    let lock = crate::build::product_lock(path)?;
    let mut waiting = None;
    loop {
        match lock.try_lock() {
            Ok(()) => return Ok(Some(lock)),
            Err(TryLockError::Error(error)) => return Err(error),
            Err(TryLockError::WouldBlock) => {
                if activity.as_ref().is_some_and(|a| a.cancelled())
                    || gone.as_ref().is_some_and(|f| f())
                {
                    return Err(io::Error::other("stopped waiting for Cargo products"));
                }
                waiting.get_or_insert_with(|| {
                    steps::waiting(format!("published products in use in {tree}"))
                });
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    }
}

fn program(word: &str) -> &str {
    let name = word
        .trim_matches(['"', '\''])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default();
    name.strip_suffix(".exe").unwrap_or(name)
}

// Only a command position counts. In particular an argument naming Cargo, and
// a nested "ignite run -- cargo ..." which acquires its own lock, are not writers
// in the enclosing command. Shell scripts launched by path are opaque.
fn invokes_cargo(args: &[String]) -> bool {
    let mut words = args.iter().map(String::as_str).peekable();
    if words.peek().is_some_and(|s| program(s) == "env") {
        words.next();
        while words
            .peek()
            .is_some_and(|s| s.contains('=') || s.starts_with('-'))
        {
            words.next();
        }
    }
    let Some(command) = words.next() else {
        return false;
    };
    match program(command) {
        "cargo" | "cargo-nextest" => true,
        "sh" | "bash" | "zsh" | "dash" | "cmd" | "pwsh" | "powershell" => {
            while let Some(flag) = words.next() {
                if flag == "/c"
                    || flag.eq_ignore_ascii_case("-command")
                    || flag.starts_with('-') && flag.ends_with('c')
                {
                    return words.next().is_some_and(shell_invokes_cargo);
                }
                if !flag.starts_with('-') && !flag.starts_with('/') {
                    break;
                }
            }
            false
        }
        _ => false,
    }
}

fn shell_invokes_cargo(script: &str) -> bool {
    let mut quote = None;
    let mut escaped = false;
    script
        .split(|ch| {
            if escaped {
                escaped = false;
            } else if ch == '\\' && quote != Some('\'') {
                escaped = true;
            } else if quote == Some(ch) {
                quote = None;
            } else if quote.is_none() {
                if matches!(ch, '\'' | '"') {
                    quote = Some(ch);
                } else if matches!(ch, '\n' | ';' | '&' | '|' | '{' | '(') {
                    return true;
                }
            }
            false
        })
        .any(|segment| {
            let mut rest = segment.split_whitespace().skip_while(|word| {
                word.contains('=')
                    || matches!(
                        program(word),
                        "env" | "exec" | "time" | "command" | "then" | "do" | "!"
                    )
            });
            rest.next()
                .is_some_and(|word| matches!(program(word), "cargo" | "cargo-nextest"))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ignite_core::ids::TreeId;

    #[test]
    fn a_shell_verification_excludes_another_cargo_command_for_the_whole_run() {
        let root =
            ignite_core::test_files::temp_dir().join(format!("cargo-lock-{}", std::process::id()));
        let tree = TreeId::new("tree-03").unwrap();
        let path = root.join(tree.as_str());
        std::fs::create_dir_all(&path).unwrap();
        let args = |command: &[&str]| command.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let first = args(&[
            "bash",
            "-c",
            "cargo fmt --all && { cargo nextest run --locked && cargo clippy; }",
        ]);
        let second = args(&[
            "bash",
            "-c",
            "cargo fmt --all && { cargo clippy --locked && cargo nextest run; }",
        ]);
        let lock = writer(&path.join("ignite"), &first, Some(&tree))
            .unwrap()
            .unwrap();
        assert!(invokes_cargo(&second));
        let another = crate::build::product_lock(&path).unwrap();
        assert!(matches!(another.try_lock(), Err(TryLockError::WouldBlock)));
        drop(lock);
        assert!(writer(&path, &second, Some(&tree)).unwrap().is_some());
        for command in [
            args(&["cargo", "test"]),
            args(&["env", "RUSTFLAGS=-Copt-level=1", "/bin/cargo", "build"]),
            args(&["sh", "-ec", "cd ignite; cargo nextest run"]),
            args(&["cmd", "/c", "cargo.exe check"]),
        ] {
            assert!(invokes_cargo(&command));
        }
        for command in [
            args(&["echo", "cargo"]),
            args(&["bash", "-c", "echo 'x; cargo' && echo cargo"]),
            args(&["sh", "-c", "ignite run -- cargo test"]),
            args(&["sh", "-c", "python cargo.py"]),
        ] {
            assert!(!invokes_cargo(&command));
        }
    }
}
