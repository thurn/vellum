//! Memory limits for the commands Ignite runs, so that one which exhausts memory is ended by
//! itself while the daemon, the hub connection and ssh keep working ("Memory limits on Linux"
//! in `docs/ignite.md`). Only Linux with a systemd user manager has them.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{Confinement, limit_all_runs, runs_slice};

/// What the kernel ends when a command's memory limit is reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Victim {
    /// Every process of the command at once, so that no part of it carries on and reports a
    /// failure of its own.
    WholeRun,
    /// Only the largest process: for a worker's turn, whose agent then sees that one command of
    /// its own was killed and goes on.
    LargestProcess,
}

/// The most memory one command may use: two thirds of the machine's, the share of the cores
/// that one command may hold.
pub fn run_limit_bytes(total: u64) -> u64 {
    total / 3 * 2
}

/// The most memory that all of Ignite's commands may use together. The last sixth is left to
/// the daemon, ssh and the rest of the system.
pub fn all_runs_limit_bytes(total: u64) -> u64 {
    total / 6 * 5
}

/// The swap that all of Ignite's commands may use together. It is small, because a machine that
/// swaps heavily answers nobody long before its memory runs out.
pub fn all_runs_swap_bytes(total: u64) -> u64 {
    total / 16
}

/// Where commands cannot be limited.
#[cfg(not(target_os = "linux"))]
#[derive(Debug)]
pub struct Confinement;

#[cfg(not(target_os = "linux"))]
impl Confinement {
    pub fn open(_name: &str, _limit_bytes: u64, _victim: Victim) -> std::io::Result<Self> {
        Err(std::io::ErrorKind::Unsupported.into())
    }

    pub fn admit(&self, _command: &mut std::process::Command) -> std::io::Result<()> {
        Ok(())
    }

    pub fn finish(self, _end_rest: bool) -> bool {
        false
    }
}

/// Limits what all of Ignite's commands use together. Does nothing on this system.
#[cfg(not(target_os = "linux"))]
pub fn limit_all_runs() -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_run_cannot_take_the_memory_of_all_runs_nor_all_runs_the_machines() {
        for gib in [4, 16, 31, 128] {
            let total = gib << 30;
            assert!(run_limit_bytes(total) < all_runs_limit_bytes(total));
            assert!(all_runs_limit_bytes(total) + (total / 8) < total);
        }
    }
}
