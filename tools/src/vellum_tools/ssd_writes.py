"""Capture and compare macOS device and APFS write counters."""

from __future__ import annotations

import argparse
import json
import plistlib
import subprocess
import sys
from datetime import UTC, datetime
from pathlib import Path
from typing import Any


def read_plist(*command: str) -> Any:
    return plistlib.loads(subprocess.check_output(command))


def counter(value: object) -> int | None:
    if isinstance(value, int) and not isinstance(value, bool) and 0 <= value < 2**64:
        return value
    return None


def device_snapshot(disk: str, drivers: list[dict[str, Any]]) -> dict[str, Any]:
    # Match the driver's direct whole-media child. Partition, container and
    # volume statistics describe other layers of the same writes.
    matches = [
        (driver, media)
        for driver in drivers
        for media in driver.get("IORegistryEntryChildren", [])
        if media.get("Whole") is True and media.get("BSD Name") == disk
    ]
    driver, media = matches[0] if len(matches) == 1 else ({}, {})
    return {
        "disk": disk,
        # Registry IDs identify these instances for the lifetime of one boot.
        # A new driver or whole-media object breaks counter continuity.
        "driver_id": counter(driver.get("IORegistryEntryID")),
        "media_id": counter(media.get("IORegistryEntryID")),
        "bytes_written": counter(driver.get("Statistics", {}).get("Bytes (Write)")),
    }


def volume_snapshots(
    disk_members: set[str],
    containers: list[dict[str, Any]],
    entries: list[dict[str, Any]],
) -> dict[str, dict[str, Any]]:
    registry = {
        (entry.get("BSD Name"), entry.get("UUID", "").upper()): entry
        for entry in entries
    }
    volumes = {}
    for container in containers:
        stores = {store["DeviceIdentifier"] for store in container["PhysicalStores"]}
        if not stores or not stores <= disk_members:
            continue
        for volume in container["Volumes"]:
            volume_id = volume["APFSVolumeUUID"].upper()
            entry = registry.get((volume["DeviceIdentifier"], volume_id), {})
            stats = entry.get("Statistics", {})
            volumes[volume_id] = {
                "name": volume.get("Name", volume["DeviceIdentifier"]),
                "registry_id": counter(entry.get("IORegistryEntryID")),
                "data_bytes_written": counter(
                    stats.get("Bytes written to block device")
                ),
                "metadata_bytes_written": counter(
                    stats.get("Metadata: Number of bytes written")
                ),
            }
    return volumes


def capture() -> dict[str, Any]:
    disks = read_plist("diskutil", "list", "-plist", "internal", "physical")
    whole_disks = disks["AllDisksAndPartitions"]
    if len(whole_disks) != 1:
        raise ValueError(
            f"expected one internal physical disk, found {len(whole_disks)}"
        )
    selected = whole_disks[0]
    disk = selected["DeviceIdentifier"]
    disk_members = {
        disk,
        *(part["DeviceIdentifier"] for part in selected.get("Partitions", [])),
    }
    containers = read_plist("diskutil", "apfs", "list", "-plist")["Containers"]
    boot_id = subprocess.check_output(
        ("sysctl", "-n", "kern.bootsessionuuid"), text=True
    ).strip()
    if not boot_id:
        raise ValueError("macOS did not report a boot session UUID")

    timestamp = datetime.now(UTC).isoformat()
    drivers = read_plist(
        "ioreg", "-a", "-l", "-r", "-c", "IOBlockStorageDriver", "-d", "2"
    )
    entries = read_plist("ioreg", "-a", "-l", "-r", "-c", "AppleAPFSVolume", "-d", "1")
    return {
        "timestamp": timestamp,
        "boot_id": boot_id,
        "device": device_snapshot(disk, drivers),
        "volumes": volume_snapshots(disk_members, containers, entries),
    }


def tb_per_day(before: object, after: int | None, seconds: float) -> float | None:
    start = counter(before)
    if seconds <= 0 or start is None or after is None or after < start:
        return None
    return (after - start) / 10**12 * (86_400 / seconds)


def compare(before: dict[str, Any], after: dict[str, Any]) -> dict[str, Any]:
    if not isinstance(before, dict):
        raise ValueError("the baseline must be a JSON snapshot")
    old_device = before.get("device")
    old_volumes = before.get("volumes")
    stamp = before.get("timestamp")
    if not isinstance(old_device, dict) or not isinstance(old_volumes, dict):
        raise ValueError("the baseline must include a device and APFS volumes")
    if not isinstance(stamp, str) or not isinstance(before.get("boot_id"), str):
        raise ValueError("the baseline must include a timestamp and boot ID")
    then = datetime.fromisoformat(stamp)
    if then.tzinfo is None:
        raise ValueError("the baseline timestamp must include a time zone")
    elapsed = (datetime.fromisoformat(after["timestamp"]) - then).total_seconds()

    device = after["device"]
    ids = (device["driver_id"], device["media_id"])
    old_ids = (
        counter(old_device.get("driver_id")),
        counter(old_device.get("media_id")),
    )
    reason = None
    if before["boot_id"] != after["boot_id"]:
        reason = "boot_changed"
    elif None in ids or None in old_ids:
        reason = "device_identity_unavailable"
    elif ids != old_ids:
        reason = "device_changed"
    elif elapsed <= 0:
        reason = "nonpositive_elapsed"

    seconds = elapsed if reason is None else 0.0
    volumes = {}
    for volume_id, volume in after["volumes"].items():
        previous = old_volumes.get(volume_id)
        if (
            not isinstance(previous, dict)
            or volume["registry_id"] is None
            or volume["registry_id"] != counter(previous.get("registry_id"))
        ):
            previous = {}
        volumes[volume_id] = {
            "data": tb_per_day(
                previous.get("data_bytes_written"),
                volume["data_bytes_written"],
                seconds,
            ),
            "metadata": tb_per_day(
                previous.get("metadata_bytes_written"),
                volume["metadata_bytes_written"],
                seconds,
            ),
        }
    return {
        "baseline_timestamp": stamp,
        "elapsed_seconds": elapsed,
        "unavailable_reason": reason,
        "device_tb_per_day": tb_per_day(
            old_device.get("bytes_written"), device["bytes_written"], seconds
        ),
        "volumes_tb_per_day": volumes,
    }


def run(args: argparse.Namespace) -> int:
    if sys.platform != "darwin":
        print("ssd-writes requires macOS", file=sys.stderr)
        return 1
    try:
        snapshot = capture()
        if args.compare is not None:
            baseline = json.loads(args.compare.read_text(encoding="utf-8"))
            snapshot["comparison"] = compare(baseline, snapshot)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"ssd-writes: {error}", file=sys.stderr)
        return 1
    print(json.dumps(snapshot, indent=2, sort_keys=True))
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = sub.add_parser(
        "ssd-writes",
        help="capture macOS device and APFS write counters as JSON",
        epilog=(
            "APFS data counts volume writes to the block device. Metadata uses the "
            "separate APFS metadata counter. A missing counter or rate is null."
        ),
    )
    parser.add_argument(
        "--compare",
        type=Path,
        metavar="SNAPSHOT",
        help="include separate device and APFS rates in decimal TB/day",
    )
    parser.set_defaults(func=run)
