"""Shares the calibrated verifier's counts of commits with the machines that share its
calibration, through the hub's public artifacts.

A count that is over the bar or near it is compared with the count of the commit the work
started from. A cloud container has no stored count of that commit, so it built and counted
it again in every session, about half of a run's CPU time. The verifier that owns the
calibration publishes each commit's output that it counts, and the pack builder counts each
`staging` tip (`cloud_pack.publish_count`). A sharer downloads it, and counts the commit
itself when none is published under its name. The name is `count_gate.count_key`, so the
source trees, the tools, the calibration and the counting command all match.

Every failure here is only reported: the run then counts as it would have.
"""

from __future__ import annotations

import io
import subprocess
import tarfile
import tempfile
from pathlib import Path

from . import bench, oracle_pack, paths, vm_host
from .calibration import PACKAGE_PREFIX, Profile

MEMBER = "count.out"
SECONDS = 60


def shared_runtime(runtime: dict[str, str]) -> dict[str, str]:
    """`runtime` without the distribution packages, which a sharer's profile pins to the
    versions that give the owner's count (`calibration.require_runtime`) and which may differ
    from the owner's own."""
    return {k: v for k, v in runtime.items() if not k.startswith(PACKAGE_PREFIX)}


def artifact_name(key: str) -> str:
    """An artifact's key has only letters and digits after the kind's last hyphen."""
    return f"count-{key.replace('-', '')}.tar.gz"


def publish(profile: Profile, key: str, out: str) -> None:
    """Uploads `out` as the count `key`, from the verifier that owns a calibration. A sharer,
    a Lima or WSL guest (whose profiles nobody shares) and an uncalibrated relative run
    publish nothing."""
    if not vm_host.NATIVE or profile.sharer or not profile.limits:
        return
    data = out.encode()
    with tempfile.TemporaryDirectory() as scratch:
        file = Path(scratch) / artifact_name(key)
        with tarfile.open(file, "w:gz") as archive:
            info = tarfile.TarInfo(MEMBER)
            info.size = len(data)
            archive.addfile(info, io.BytesIO(data))
        command = ["ignite", "artifact", "put", str(file), "--name", file.name]
        try:
            subprocess.run(command, check=True, capture_output=True, timeout=SECONDS)
        except (OSError, subprocess.SubprocessError) as error:
            bench.log(f"could not publish this count: {error}")


def fetch(profile: Profile, key: str) -> str | None:
    """The owner's published output of the count `key`, for a sharer; `None` for any other
    machine and when there is none."""
    url = oracle_pack.artifacts_url(paths.REPO) if profile.sharer else None
    if url is None:
        return None
    name = artifact_name(key)
    with tempfile.TemporaryDirectory() as scratch:
        file = Path(scratch) / name
        command = ["curl", "-fsSL", "--max-time", str(SECONDS), "-o", str(file)]
        try:
            got = subprocess.run(
                [*command, f"{url}/{name}"], check=False, capture_output=True
            )
            if got.returncode != 0:
                return None
            with tarfile.open(file, "r:gz") as archive:
                member = archive.extractfile(MEMBER)
                return member.read().decode() if member else None
        except (OSError, tarfile.TarError, KeyError, UnicodeError) as error:
            bench.log(f"could not read the published count {name}: {error}")
            return None
