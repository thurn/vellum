"""Whose turn it is in the virtual machine that counts instructions, and the counts it keeps.

Every function here returns a shell script that runs in the guest, or on a Linux host that counts
on itself. Runs take turns under one lock, in the order they arrived ([`locked`]), and the output
of a commit's count is stored so that a later run prints it ([`reusing`]).
"""

from __future__ import annotations

import os
import shlex
from pathlib import Path

from . import vm_host
from .progress import MARK

VM_LOCK = "$HOME/bench-count.lock"  # held while a run provisions, builds and counts
# Held shared by each run someone waits for, so that a low-priority run goes after it ([`locked`]).
VM_TURN = "$HOME/bench-turn.lock"
# The waiting runs, a folder for each priority. A run's file is named after its place in the
# order of arrival, and the run holds a lock on it until it has `VM_LOCK` ([`in_turn`]).
VM_QUEUE = "$HOME/bench-queue"
# The output of each count of a commit, which a later request for the same count prints.
VM_COUNTS = "$HOME/bench-counts"
COUNT_DAYS = 30


def progress(line: str) -> str:
    """The shell command that reports `line` as an advance (`progress.run`)."""
    return f'echo "{MARK}{line}" >&2'


def waiting(message: str) -> str:
    """Identify the current run even when several places separate it from this waiter."""
    return f'{message}, held by $(cat "{VM_LOCK}")'


def in_turn(queue: str, take: str) -> str:
    """Runs `take`, which waits for `VM_LOCK`, once every run that joined `queue` earlier has the
    lock or is gone. `flock` hands a freed lock to any waiter, so a run once lost its turn to one
    that arrived later. The kernel drops the lock on a run's file when its shell exits, however,
    so a stopped run holds nobody up. A new place is one past the last file still there, and a
    waiting run keeps its own file, so no place before it is ever used again."""
    folder = f"{VM_QUEUE}/{queue}"
    return f"""mkdir -p "{folder}"
exec 6>"{folder}/.lock"
flock 6
place=$(ls "{folder}" | sort -n | tail -n 1)
place=$((${{place:-0}} + 1))
exec 7>"{folder}/$place"
flock 7
exec 6>&-
for earlier in $(ls "{folder}" | sort -n); do
  [ "$earlier" -lt "$place" ] || break
  if {{ exec 5<"{folder}/$earlier"; }} 2>/dev/null; then
    if ! flock -n 5; then
      ahead=0
      for n in $(ls "{folder}"); do
        if [ "$n" -ge "$earlier" ] && [ "$n" -lt "$place" ]; then ahead=$((ahead + 1)); fi
      done
      {progress(waiting("VM queue: $ahead earlier run(s) still ahead"))}
      while ! flock -w 300 5; do
        echo "{waiting('bench: still waiting behind an earlier run')}" >&2
      done
    fi
    rm -f -- "{folder}/$earlier"
    exec 5<&-
  fi
done
{take}
rm -f -- "{folder}/$place"
exec 7>&-"""


def locked(
    script: str,
    background: bool | None = None,
    *,
    wait: bool = True,
    holder: str = "bench",
) -> str:
    """`script` holding the VM's lock, which the kernel drops when the shell exits, however. A
    run someone waits for holds `VM_TURN` shared while it waits and runs; a low-priority run
    (`background`, by default `vm_host.background`) takes `VM_LOCK` only while it can hold
    `VM_TURN` alone, since a worker's `just client gate --gpu` once waited 66 minutes behind
    low-priority runs. A run that has started still goes first. Runs of the same priority go in
    the order they arrived ([`in_turn`]). With `wait=False`, try both locks once without taking
    a turn ahead of a waiter.
    """
    # A waiter opens the lock without truncating the current holder's description.
    # Write through the same inode only after flock grants exclusive access.
    claim = f'printf \'%s (pid %s)\\n\' {shlex.quote(holder)} "$$" >"{VM_LOCK}"'
    if not wait:
        return f"""exec 8>"{VM_TURN}"
exec 9>>"{VM_LOCK}"
if flock -n -x 8 && flock -n 9; then
  {claim}
  flock -u 8
  {script}
else
  echo "bench: the VM is busy; skipping optional counts" >&2
  false
fi"""
    if background is None:
        background = vm_host.background()
    if not background:
        take = f"""if ! flock -n 9; then
  {progress(waiting("VM queue: next in line, waiting for the VM"))}
  while ! flock -w 300 9; do
    echo "{waiting('bench: still waiting for the VM lock')}" >&2
  done
fi
{claim}"""
        return f"""exec 8>"{VM_TURN}"
flock -s 8
exec 9>>"{VM_LOCK}"
{in_turn("waited-for", take)}
{progress("VM turn: this run holds the VM")}
{script}"""
    take = f"""waited=""
while :; do
  if flock -n -x 8; then
    if flock -n 9; then flock -u 8; break; fi
    flock -u 8
  fi
  if [ -z "$waited" ]; then
    {progress(waiting("VM queue: the VM is busy or a waited-for run goes first"))}
    waited=$SECONDS
  elif (( SECONDS - waited >= 300 )); then
    echo "{waiting('bench: still waiting for the VM lock')}" >&2
    waited=$SECONDS
  fi
  sleep 5
done
{claim}"""
    return f"""exec 8>"{VM_TURN}"
exec 9>>"{VM_LOCK}"
{in_turn("low-priority", take)}
{progress("VM turn: this run holds the VM")}
{script}"""


def stored_count(key: str) -> str:
    """The file in the VM with the output of the count `key` names."""
    return f"{VM_COUNTS}/{shlex.quote(key)}"


def read_local_count(key: str) -> str | None:
    """Read native verifier output without starting a guest command."""
    if vm_host.NATIVE and (home := os.environ.get("HOME")):
        folder = Path(VM_COUNTS.replace("$HOME", home))
        try:
            return (folder / key).read_text(encoding="utf-8") or None
        except (OSError, UnicodeError):
            return None
    return None


def reusing(script: str, key: str) -> str:
    """`script`, which counts under the lock, unless the output of the count `key` is stored.
    It looks before waiting, and again once it has the lock, since a run ahead of it may have
    counted the same inputs. A count that succeeds is stored."""
    stored = stored_count(key)
    use = f"""if [ -s {stored} ]; then
  echo "bench: reusing the stored count for these benchmark inputs" >&2
  cat {stored}
else"""
    # A pipeline on the left of && disables errexit throughout the build. Keep
    # publication separate so a failed sync or compile cannot cache stale output.
    count = f"""{use}
mkdir -p "{VM_COUNTS}"
find "{VM_COUNTS}" -type f -mtime +{COUNT_DAYS} -delete
set -eo pipefail
{{
{script}
}} | tee {stored}.new
mv -f {stored}.new {stored}
fi"""
    return f"{use}\n{locked(count, holder=key)}\nfi\n"
