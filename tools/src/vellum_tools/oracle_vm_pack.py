"""`vl oracle-pack`: builds the oracles and packs them as `oracles-<key>.tar.zst`
(`oracle_pack.py` says what the archive holds and why).

On macOS the archive is built inside the Lima VM (`just client vm`), so that anything native in
the build matches the container's Linux; on Linux it is built in place. This is a module of its
own because the VM path needs `bench`, and `oracles.py` imports `oracle_pack` on every oracle
check: kept there, `bench` and its imports would be inputs of each oracle check family.
"""

from __future__ import annotations

import argparse
import os
import shlex
import subprocess
import sys
from pathlib import Path

from . import oracle_pack

# What the VM needs of the checkout: the Python tools and the harnesses they build from.
VM_SOURCE: str = "$HOME/oracle-pack-source"
VM_CACHE: str = "$HOME/oracle-pack-cache"
VM_OUT: str = "$HOME/oracle-pack-out.tar.zst"
VM: str = "vellum3d-bench"
APT_PACKAGES: str = "openjdk-21-jdk-headless maven zstd git"
CHECKS: Path = Path("ignite/checks/oracle.toml")
# The data files that `oracles.py` reads when it is imported.
DATA: tuple[str, ...] = (
    "data/oracle-exporter-gaps.json",
    "data/oracle-divergences.json",
)


def pack_in_vm(out: Path) -> int:
    """Sends this checkout's tools to the VM, builds and packs there, and copies the archive
    out. The VM mounts only the main checkout, so a worktree's files go in over stdin.
    """
    from . import bench

    code = bench.vm_ensure(VM, 8, 12)
    if code != 0:
        return code
    sent = subprocess.run(
        ["tar", "-cf", "-", "tools/src", "tools/oracles", str(CHECKS), *DATA],
        cwd=oracle_pack.REPO,
        env={**os.environ, "COPYFILE_DISABLE": "1"},
        stdout=subprocess.PIPE,
        check=True,
    ).stdout
    script = f"""set -e
if ! dpkg -s {APT_PACKAGES} >/dev/null 2>&1; then
  sudo apt-get update -qq
  sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq {APT_PACKAGES}
fi
rm -rf {VM_SOURCE}; mkdir -p {VM_SOURCE} {VM_CACHE}
tar -xf - -C {VM_SOURCE}
cd {VM_SOURCE}
VELLUM_CACHE={VM_CACHE} PYTHONPATH=tools/src python3 -m vellum_tools.oracle_pack build {VM_OUT}
"""
    command = bench.vm_command(script, VM, "/")
    code = subprocess.run(command, input=sent, check=False).returncode
    if code != 0:
        return code
    home = subprocess.run(
        bench.vm_command("echo $HOME", VM, "/"), capture_output=True, text=True
    ).stdout.strip()
    return subprocess.run(
        ["limactl", "copy", f"{VM}:{home}/{Path(VM_OUT).name}", str(out)], check=False
    ).returncode


def pack(_args: argparse.Namespace) -> int:
    """Writes `oracles-<key>.tar.zst` in the current directory, ready for `ignite artifact
    put`, and prints the command."""
    out = Path.cwd() / oracle_pack.archive_name()
    if sys.platform.startswith("linux"):
        code = oracle_pack.build_and_pack(out)
    else:
        code = pack_in_vm(out)
    if code == 0:
        print(f"upload with: ignite artifact put {shlex.quote(str(out))}")
    return code


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "oracle-pack",
        help="build the oracles in the Linux VM and pack them as oracles-<key>.tar.zst",
    )
    p.set_defaults(func=pack)
