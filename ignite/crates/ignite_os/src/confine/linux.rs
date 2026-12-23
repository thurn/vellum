//! The Linux half of `confine`: each command runs in a systemd scope (a cgroup that systemd
//! makes for processes it did not start itself) with a memory limit, and all the scopes are in
//! one slice with a limit of its own.
//!
//! `systemd-run` makes the scope around a small process, `cat`, which holds the scope open and
//! exits when its standard input closes, so also when the supervisor dies. The command then
//! joins the scope between `fork` and `exec`. Running the command under `systemd-run` itself
//! would lose it whenever the scope could not be made. The supervisor stays outside, so it
//! survives to write the result.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::os::fd::AsRawFd;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use super::{Victim, all_runs_limit_bytes, all_runs_swap_bytes};

/// The slice that holds every command's scope.
const SLICE: &str = "ignite.slice";
/// Where cgroup v2 is mounted on a machine that systemd manages.
const CGROUPS: &str = "/sys/fs/cgroup";
/// How long the user manager may take to make a scope, which normally takes 30 ms. The command
/// then starts without a limit, since a slow manager must not stop all work.
const SCOPE_WAIT: Duration = Duration::from_secs(10);

/// How long killed processes may take to leave their scope. One in an uninterruptible wait for
/// a disk can take longer, and the command's result must not wait for it.
const KILL_WAIT: Duration = Duration::from_secs(5);

/// A scope with a memory limit, for one command.
#[derive(Debug)]
pub struct Confinement {
    /// The `cat` that holds the scope open.
    holder: Child,
    cgroup: PathBuf,
    victim: Victim,
}

impl Confinement {
    /// Makes the scope `<name>.scope`. Fails where there is no systemd user manager, as in a
    /// container.
    pub fn open(name: &str, limit_bytes: u64, victim: Victim) -> io::Result<Self> {
        let mut holder = Command::new("systemd-run")
            .args(["--user", "--scope", "--quiet", "--collect"])
            .arg(format!("--unit={name}"))
            .arg(format!("--slice={SLICE}"))
            .arg(format!("--property=MemoryMax={limit_bytes}"))
            .arg(format!("--property=MemorySwapMax={}", limit_bytes / 8))
            .arg("--property=OOMPolicy=continue")
            .args(["--", "cat"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        // The kernel ends the whole group, not systemd: with `OOMPolicy=kill` systemd also sends
        // `SIGTERM` when it hears of the first kill. That sometimes reached the holder before the
        // kernel's `SIGKILL`, and then looked like a stop that had nothing to do with memory.
        let made = scope_of(&mut holder).and_then(|cgroup| {
            if victim == Victim::WholeRun {
                fs::write(cgroup.join("memory.oom.group"), "1")?;
            }
            Ok(cgroup)
        });
        match made {
            Ok(cgroup) => Ok(Self {
                holder,
                cgroup,
                victim,
            }),
            Err(error) => {
                let _ = holder.kill();
                let _ = holder.wait();
                Err(error)
            }
        }
    }

    /// Makes `command` join the scope before it starts, with everything it will start.
    pub fn admit(&self, command: &mut Command) -> io::Result<()> {
        let procs = File::options()
            .write(true)
            .open(self.cgroup.join("cgroup.procs"))?;
        // SAFETY: the closure runs between `fork` and `exec` and only calls `write`, which is
        // async-signal-safe, on a descriptor that it owns, with a static buffer.
        unsafe {
            command.pre_exec(move || {
                // "0" names the writing process. A process that cannot move runs without a
                // limit.
                libc::write(procs.as_raw_fd(), c"0".as_ptr().cast(), 1);
                Ok(())
            });
        }
        Ok(())
    }

    /// Lets the scope go once the command has exited, and returns whether the kernel ended the
    /// whole command because it, or all commands together, ran out of memory. With `end_rest` it
    /// also kills whatever is still in the scope: a process that left the command's process group
    /// is not reached by a signal to the group.
    pub fn finish(mut self, end_rest: bool) -> bool {
        // The kernel counts the kill before it sends the signal. Once the scope is empty its
        // files are gone, and how the holder ended still tells.
        let counted = fs::read_to_string(self.cgroup.join("memory.events"))
            .is_ok_and(|events| oom_kills(&events) > 0);
        drop(self.holder.stdin.take());
        let killed = self
            .holder
            .wait()
            .is_ok_and(|status| status.signal() == Some(libc::SIGKILL));
        // After the holder has gone, so that this kill is not taken for one for memory.
        if end_rest {
            kill_all(&self.cgroup);
        }
        self.victim == Victim::WholeRun && (counted || killed)
    }
}

/// Kills every process in the scope and waits until they are gone. A scope with no process left
/// is removed, so its files cannot be opened and there is nothing to do.
fn kill_all(cgroup: &Path) {
    if fs::write(cgroup.join("cgroup.kill"), "1").is_err() {
        return;
    }
    let began = Instant::now();
    while began.elapsed() < KILL_WAIT
        && fs::read_to_string(cgroup.join("cgroup.procs")).is_ok_and(|procs| !procs.is_empty())
    {
        thread::sleep(Duration::from_millis(10));
    }
}

/// Waits until the scope holds `holder` and returns the scope's cgroup folder. `systemd-run`
/// becomes `cat` only once the scope exists, so a line that comes back proves that it does.
fn scope_of(holder: &mut Child) -> io::Result<PathBuf> {
    let not_made = || io::Error::other("systemd made no scope");
    let stdout = holder.stdout.take().ok_or_else(not_made)?;
    let (answer, answered) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let read = BufReader::new(stdout).read_line(&mut line);
        let _ = answer.send(read.is_ok_and(|length| length > 0));
    });
    holder
        .stdin
        .as_mut()
        .ok_or_else(not_made)?
        .write_all(b"\n")?;
    if answered.recv_timeout(SCOPE_WAIT) != Ok(true) {
        return Err(not_made());
    }
    let group = fs::read_to_string(format!("/proc/{}/cgroup", holder.id()))?;
    let path = group
        .lines()
        .find_map(|line| line.strip_prefix("0::/"))
        .filter(|path| path.rsplit('.').next() == Some("scope"))
        .ok_or_else(not_made)?;
    Ok(Path::new(CGROUPS).join(path))
}

/// The `oom_kill` count of a `memory.events` file.
fn oom_kills(events: &str) -> u64 {
    events
        .lines()
        .find_map(|line| line.strip_prefix("oom_kill "))
        .and_then(|count| count.trim().parse().ok())
        .unwrap_or(0)
}

/// Sets the limits of the slice that holds every command, until the machine restarts.
pub fn limit_all_runs() -> io::Result<()> {
    let total = crate::system::total_memory_bytes()?;
    let out = Command::new("systemctl")
        .args(["--user", "set-property", "--runtime", SLICE])
        .arg(format!("MemoryMax={}", all_runs_limit_bytes(total)))
        .arg(format!("MemorySwapMax={}", all_runs_swap_bytes(total)))
        .stdin(Stdio::null())
        .output()?;
    if out.status.success() {
        return Ok(());
    }
    let error = String::from_utf8_lossy(&out.stderr);
    Err(io::Error::other(format!(
        "systemctl --user set-property {SLICE}: {}",
        error.trim()
    )))
}

/// The cgroup of the slice that holds every command, for a process of the same user manager in
/// the cgroup `own`.
pub fn runs_slice(own: &Path) -> Option<PathBuf> {
    own.ancestors()
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("user@") && name.ends_with(".service"))
        })
        .map(|manager| manager.join(SLICE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_runs_slice_is_beside_the_daemons_own_slice() {
        let manager = "/user.slice/user-1000.slice/user@1000.service";
        assert_eq!(
            runs_slice(Path::new(&format!(
                "{manager}/app.slice/ignite-daemon.service"
            ))),
            Some(PathBuf::from(format!("{manager}/ignite.slice")))
        );
        assert_eq!(runs_slice(Path::new("/system.slice/ignite.service")), None);
    }

    #[test]
    fn only_kills_count_as_kills() {
        assert_eq!(
            oom_kills("max 39\noom 1\noom_kill 2\noom_group_kill 1\n"),
            2
        );
        assert_eq!(oom_kills("max 39\noom 1\noom_kill 0\n"), 0);
    }
}
