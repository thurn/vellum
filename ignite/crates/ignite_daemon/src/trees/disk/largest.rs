//! Which directories hold the most, for the message of a command that ran out of disk space.

use std::fs;
use std::path::{Path, PathBuf};

use super::ceiling::logical_file_bytes;

/// How deep below a root a directory is still named.
const DEPTH: usize = 5;

/// The `count` largest directories below `roots`, largest first, none inside another. A
/// directory with more than half its bytes in one subdirectory gives way to that subdirectory,
/// so the answer is `target/debug/incremental` rather than `target`. Directories that cannot be
/// read count as empty.
pub(crate) fn largest_directories(roots: &[PathBuf], count: usize) -> Vec<(u64, PathBuf)> {
    let mut found = Vec::new();
    let mut file_bytes = logical_file_bytes();
    for root in roots {
        let inside_another = roots
            .iter()
            .any(|other| other != root && root.starts_with(other));
        if !inside_another {
            walk(root, 0, &mut file_bytes, &mut found);
        }
    }
    found.sort_by(|a, b| b.cmp(a));
    let mut largest: Vec<(u64, PathBuf)> = Vec::new();
    for (bytes, path) in found {
        if largest.len() == count {
            break;
        }
        let nested =
            |(_, other): &(u64, PathBuf)| path.starts_with(other) || other.starts_with(&path);
        if !largest.iter().any(nested) {
            largest.push((bytes, path));
        }
    }
    largest
}

fn walk(
    path: &Path,
    depth: usize,
    file_bytes: &mut impl FnMut(&Path, &fs::Metadata) -> u64,
    found: &mut Vec<(u64, PathBuf)>,
) -> u64 {
    let (mut total, mut largest_child) = (0_u64, 0_u64);
    for entry in fs::read_dir(path).into_iter().flatten().flatten() {
        let path = entry.path();
        // Links are not followed.
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            let bytes = walk(&path, depth + 1, file_bytes, found);
            largest_child = largest_child.max(bytes);
            total = total.saturating_add(bytes);
        } else if meta.is_file() {
            total = total.saturating_add(file_bytes(&path, &meta));
        }
    }
    let in_one_child = largest_child > total / 2;
    if total > 0 && (1..=DEPTH).contains(&depth) && (depth == DEPTH || !in_one_child) {
        found.push((total, path.to_path_buf()));
    }
    total
}

#[test]
fn the_largest_directories_are_named_where_their_bytes_are() {
    let root = ignite_core::test_files::temp_dir().join(format!("largest-{}", std::process::id()));
    let write = |path: &str, bytes: usize| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![0; bytes]).unwrap();
    };
    write("tree/target/debug/incremental/a/x", 4000);
    write("tree/target/debug/incremental/b/x", 4000);
    write("tree/target/debug/deps/lib", 3000);
    write("copy/baseline", 2000);
    write("tree/src/main.rs", 10);
    let roots = [root.clone(), root.join("tree")];
    let named = largest_directories(&roots, 3);
    fs::remove_dir_all(&root).unwrap();
    let expected = [
        (8000, "tree/target/debug/incremental"),
        (3000, "tree/target/debug/deps"),
        (2000, "copy"),
    ];
    assert_eq!(
        named,
        expected.map(|(bytes, path)| (bytes, root.join(path)))
    );
}
