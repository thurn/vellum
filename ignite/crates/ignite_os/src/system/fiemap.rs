//! Linux build trees can share most of their data with the tree they were seeded from.
//! Discount only ranges the filesystem confirms are shared, without flushing dirty files.

use std::fs::OpenOptions;
use std::os::fd::AsRawFd as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

// <linux/fiemap.h>. FS_IOC_FIEMAP encodes the size of the header alone. The caller
// supplies space for count extents immediately after it.
#[repr(C)]
#[derive(Default)]
struct Header {
    start: u64,
    length: u64,
    flags: u32,
    mapped: u32,
    count: u32,
    reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Extent {
    logical: u64,
    physical: u64,
    length: u64,
    reserved: [u64; 2],
    flags: u32,
    padding: [u32; 3],
}

#[repr(C)]
#[derive(Default)]
struct Map {
    header: Header,
    extents: [Extent; 16],
}

const LAST: u32 = 0x0001;
const SHARED: u32 = 0x2000;

/// File length less the bytes still shared with other files. On an unsupported
/// filesystem or a failed query the caller charges the full file length.
pub fn private_file_bytes(path: &Path, len: u64) -> Option<u64> {
    if len == 0 {
        return Some(0);
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .ok()?;
    let request = libc::_IOWR::<Header>(u32::from(b'f'), 11);
    let mut map = Map::default();
    map.header.count = map.extents.len() as u32;
    let mut private = len;
    while map.header.start < len {
        map.header.length = len - map.header.start;
        // SAFETY: The descriptor stays open and map has room for the header and
        // exactly the number of extents advertised in count.
        if unsafe { libc::ioctl(file.as_raw_fd(), request, &raw mut map) } != 0 {
            return None;
        }
        let extents = map.extents.get(..map.header.mapped as usize)?;
        let Some(last) = extents.last() else {
            break;
        };
        for extent in extents {
            // The last extent can cover a whole block past the end of the file.
            let end = extent.logical.checked_add(extent.length)?.min(len);
            let start = extent.logical.max(map.header.start);
            if extent.flags & SHARED != 0 {
                private = private.checked_sub(end.saturating_sub(start))?;
            }
        }
        if last.flags & LAST != 0 {
            break;
        }
        let next = last.logical.checked_add(last.length)?;
        if next <= map.header.start {
            return None;
        }
        map.header.start = next;
    }
    Some(private)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::symlink;

    #[test]
    fn a_replaced_output_cannot_redirect_the_extent_query() {
        let dir = ignite_core::test_files::temp_dir().join("fiemap");
        fs::create_dir(&dir).unwrap();
        let path = dir.join("output");
        fs::write(&path, b"private").unwrap();
        // A filesystem without FIEMAP keeps the same conservative charge.
        assert_eq!(private_file_bytes(&path, 7).unwrap_or(7), 7);
        fs::rename(&path, dir.join("other")).unwrap();
        symlink("other", &path).unwrap();
        assert_eq!(private_file_bytes(&path, 7), None);
        fs::remove_dir_all(dir).unwrap();
    }
}
