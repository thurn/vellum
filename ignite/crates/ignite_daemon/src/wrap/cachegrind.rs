//! One private directory per compiler invocation. A driver may launch rustc,
//! which in turn launches a linker. Follow only that process tree and keep
//! each process's output distinct.

use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Command;

use ignite_os::Native;
use ignite_os::usage::{ProcessUsage, UsageReader};

pub(super) fn selected(names: &str, name: &str) -> bool {
    !name.is_empty() && names.split(',').any(|requested| requested == name)
}

pub(super) fn measure(program: &str, args: &[String]) -> io::Result<(i32, ProcessUsage)> {
    let units = std::env::var_os(super::UNITS_ENV)
        .ok_or_else(|| io::Error::other("Cachegrind has no units file"))?;
    let folder = PathBuf::from(units).with_extension(format!("cachegrind-{}", std::process::id()));
    fs::create_dir(&folder)?;
    let result = run(&folder, program, args);
    let _ = fs::remove_dir_all(&folder);
    result
}

fn run(folder: &Path, program: &str, args: &[String]) -> io::Result<(i32, ProcessUsage)> {
    let path = folder.display().to_string().replace('%', "%%");
    let mut child = Command::new("valgrind")
        .args([
            "--quiet",
            "--tool=cachegrind",
            "--cache-sim=no",
            "--branch-sim=no",
            "--trace-children=yes",
        ])
        .arg(format!("--cachegrind-out-file={path}/%p"))
        .arg(program)
        .args(args)
        .spawn()
        .map_err(|e| io::Error::other(format!("cannot launch Valgrind Cachegrind: {e}")))?;
    let (status, mut usage) = Native.reap(&mut child)?;
    if status.success() {
        usage.instructions = Some(total(folder)?);
    }
    Ok((super::exit_code(status), usage))
}

pub(super) fn total(folder: &Path) -> io::Result<u64> {
    let mut total = 0_u64;
    for file in fs::read_dir(folder)? {
        let path = file?.path();
        let count = read(&path)?;
        total = total
            .checked_add(count)
            .ok_or_else(|| io::Error::other("Cachegrind total overflow"))?;
    }
    // The wire field for a compiler unit is a double. Reject any count
    // outside the range where consecutive integers are exactly representable.
    if !(1..=(1_u64 << 53)).contains(&total) {
        return Err(io::Error::other("missing or inexact Cachegrind count"));
    }
    Ok(total)
}

fn read(file: &Path) -> io::Result<u64> {
    let mut ir = false;
    let mut count = None;
    for line in BufReader::new(fs::File::open(file)?).lines() {
        let line = line?;
        if let Some(events) = line.strip_prefix("events:") {
            ir = events.trim() == "Ir";
        }
        if let Some(summary) = line.strip_prefix("summary:") {
            count = summary.trim().parse::<u64>().ok();
        }
    }
    count.filter(|n| ir && *n > 0).ok_or_else(|| {
        io::Error::other(format!(
            "no complete Cachegrind instruction count in {}",
            file.display()
        ))
    })
}
