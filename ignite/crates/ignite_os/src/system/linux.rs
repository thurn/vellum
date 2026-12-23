//! The Linux half of `system`: the clocks, the volume's size from `statvfs` and the boot time
//! from `/proc/stat`.

use std::ffi::CString;
use std::io;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::DiskSpace;

/// `CLOCK_MONOTONIC`, which stops while the machine is suspended.
pub(super) fn awake_millis() -> i64 {
    clock_millis(libc::CLOCK_MONOTONIC)
}

/// `CLOCK_BOOTTIME`, which keeps counting through suspend.
pub(super) fn continuous_millis() -> i64 {
    clock_millis(libc::CLOCK_BOOTTIME)
}

fn clock_millis(clock: libc::clockid_t) -> i64 {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: Both callers pass a valid clock ID, and time is writable.
    let result = unsafe { libc::clock_gettime(clock, &raw mut time) };
    assert_eq!(result, 0, "cannot read monotonic clock {clock}");
    time.tv_sec * 1_000 + time.tv_nsec / 1_000_000
}

/// The block counts of the volume that holds `path`, in bytes.
struct Volume {
    total: u64,
    /// Free bytes, with those reserved for the superuser.
    free: u64,
    /// The bytes the current user can still write (`f_bavail`, which leaves out the blocks
    /// reserved for the superuser).
    available: u64,
}

fn volume(path: &Path) -> io::Result<Volume> {
    let path = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path holds a NUL byte"))?;
    let mut volume = MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: `path` is NUL-terminated and `volume` is a writable `statvfs`.
    if unsafe { libc::statvfs(path.as_ptr(), volume.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call succeeded, so it filled the record.
    let volume = unsafe { volume.assume_init() };
    // The counts are `u32` on 32-bit systems and `u64` on 64-bit ones.
    #[allow(clippy::useless_conversion)]
    let (block, blocks, free, available) = (
        u64::from(volume.f_frsize),
        u64::from(volume.f_blocks),
        u64::from(volume.f_bfree),
        u64::from(volume.f_bavail),
    );
    Ok(Volume {
        total: blocks * block,
        free: free * block,
        available: available * block,
    })
}

/// The size of the volume that holds `path`, and the bytes the current user can still write.
pub fn disk_space(path: &Path) -> io::Result<DiskSpace> {
    volume(path).map(|volume| DiskSpace {
        total: volume.total,
        available: volume.available,
    })
}

/// See [`super::usable_disk_bytes`].
pub(super) fn usable_disk_bytes(path: &Path) -> io::Result<u64> {
    volume(path).map(|volume| volume.total.saturating_sub(volume.free) + volume.available)
}

/// When the machine last started, in milliseconds since the Unix epoch: the `btime` line of
/// `/proc/stat` is in whole seconds.
pub fn booted_at_millis() -> io::Result<i64> {
    parse_btime(&std::fs::read_to_string("/proc/stat")?)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "cannot read btime"))
}

/// The machine's memory in bytes: `MemTotal` in `/proc/meminfo`, which a container's limit does
/// not change.
pub fn total_memory_bytes() -> io::Result<u64> {
    let meminfo = std::fs::read_to_string("/proc/meminfo")?;
    crate::procfs::meminfo_kib(&meminfo, "MemTotal")
        .map(|kib| kib * 1024)
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
}

/// The memory in use, in bytes: the container's cgroup's `memory.current` when it can be read,
/// which counts only this container's processes, or else `MemTotal - MemAvailable` from
/// `/proc/meminfo`, the whole machine's.
pub fn used_memory_bytes() -> io::Result<u64> {
    if let Some(bytes) = std::fs::read_to_string("/sys/fs/cgroup/memory.current")
        .ok()
        .and_then(|text| text.trim().parse().ok())
    {
        return Ok(bytes);
    }
    let meminfo = std::fs::read_to_string("/proc/meminfo")?;
    let kib = |name| crate::procfs::meminfo_kib(&meminfo, name);
    kib("MemTotal")
        .zip(kib("MemAvailable"))
        .map(|(total, available)| total.saturating_sub(available) * 1024)
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
}

fn parse_btime(stat: &str) -> Option<i64> {
    let seconds: i64 = stat
        .lines()
        .find_map(|line| line.strip_prefix("btime "))?
        .trim()
        .parse()
        .ok()?;
    Some(seconds * 1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_boot_time_in_milliseconds() {
        assert_eq!(
            parse_btime("cpu 1 2 3 4\nbtime 1764000000\nprocesses 5\n"),
            Some(1_764_000_000_000)
        );
        assert_eq!(parse_btime("cpu 1 2 3 4\n"), None);
    }

    #[test]
    fn the_machine_booted_in_the_past_and_the_clocks_do_not_run_backward() {
        let booted = booted_at_millis().unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;
        assert!(0 < booted && booted <= now);
        let first = continuous_millis();
        assert!(awake_millis() > 0 && continuous_millis() >= first);
        // The boot clock counts suspend, so it is never behind the awake clock.
        assert!(continuous_millis() >= awake_millis());
    }

    #[test]
    fn the_machine_has_memory() {
        assert!(total_memory_bytes().unwrap() > 1 << 20);
    }

    #[test]
    fn a_volume_has_room_and_a_missing_path_is_an_error() {
        let space = disk_space(&ignite_core::test_files::temp_dir()).unwrap();
        assert!(space.total > 0 && space.available <= space.total);
        assert!(disk_space(Path::new("/no/such/path")).is_err());
        let usable = usable_disk_bytes(&ignite_core::test_files::temp_dir()).unwrap();
        assert!(usable > 0 && usable <= space.total);
    }
}
