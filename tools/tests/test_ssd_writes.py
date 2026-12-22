"""The macOS write report reads synthetic disk and registry property lists."""

from __future__ import annotations

import json
import plistlib
from datetime import UTC, datetime, tzinfo
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import cli, ssd_writes

TB: int = 10**12
VOLUME = "8BA72DEA-A5F0-44C6-BF11-76B2C7A90D10"
EXTERNAL = "8BA72DEA-A5F0-44C6-BF11-76B2C7A90D11"
BOOT = "8BA72DEA-A5F0-44C6-BF11-76B2C7A90D12"


def install_fixture(
    monkeypatch: pytest.MonkeyPatch,
    hour: int,
    *,
    device_bytes: int = TB,
    data_bytes: int | None = TB // 2,
    metadata_bytes: int = TB // 4,
    disk: str = "disk4",
    volume_disk: str = "disk9s1",
    name: str = "Work",
    boot: str = BOOT,
    media_id: int = 10,
    registry_id: int = 12,
) -> None:
    class FixtureClock(datetime):
        @classmethod
        def now(cls, tz: tzinfo | None = None) -> datetime:
            return datetime(2026, 12, 22, hour, tzinfo=UTC).astimezone(tz)

    def driver(child: str, entry_id: int, written: int, whole: bool) -> dict[str, Any]:
        return {
            "IORegistryEntryID": entry_id + 1,
            "Statistics": {"Bytes (Write)": written},
            "Device Characteristics": {"Serial Number": "fixture-device-serial"},
            "IORegistryEntryChildren": [
                {
                    "BSD Name": child,
                    "IORegistryEntryID": entry_id,
                    "Whole": whole,
                    "Statistics": {"Bytes (Write)": 90 * TB},
                }
            ],
        }

    def container(store: str, bsd: str, volume_id: str) -> dict[str, Any]:
        return {
            "PhysicalStores": [{"DeviceIdentifier": store}],
            "Volumes": [
                {"DeviceIdentifier": bsd, "APFSVolumeUUID": volume_id, "Name": name}
            ],
        }

    volume_stats = {
        "Metadata: Number of bytes written": metadata_bytes,
        "Metadata: Number of fsroot bytes written": metadata_bytes,
        "Bytes written by user": 50 * TB,
    }
    if data_bytes is not None:
        volume_stats["Bytes written to block device"] = data_bytes
    plists: dict[tuple[str, ...], Any] = {
        ("diskutil", "list", "-plist", "internal", "physical"): {
            "AllDisksAndPartitions": [
                {
                    "DeviceIdentifier": disk,
                    "Partitions": [{"DeviceIdentifier": f"{disk}s2"}],
                }
            ]
        },
        ("diskutil", "apfs", "list", "-plist"): {
            "Containers": [
                container("disk0s2", "disk8s1", EXTERNAL),
                container(f"{disk}s2", volume_disk, VOLUME),
            ]
        },
        ("ioreg", "-a", "-l", "-r", "-c", "IOBlockStorageDriver", "-d", "2"): [
            driver("disk0", 4, 10 * TB, True),
            driver(disk, 6, 20 * TB, False),
            driver(disk, media_id, device_bytes, True),
        ],
        ("ioreg", "-a", "-l", "-r", "-c", "AppleAPFSVolume", "-d", "1"): [
            {
                "BSD Name": "disk8s1",
                "UUID": EXTERNAL,
                "IORegistryEntryID": 100,
                "Statistics": volume_stats,
            },
            {
                "BSD Name": volume_disk,
                "UUID": VOLUME.lower(),
                "IORegistryEntryID": registry_id,
                "Statistics": volume_stats,
            },
        ],
    }

    def check_output(command: tuple[str, ...], *, text: bool = False) -> bytes | str:
        if text:
            assert command == ("sysctl", "-n", "kern.bootsessionuuid")
            return f"{boot}\n"
        return plistlib.dumps(plists[command])

    monkeypatch.setattr(ssd_writes.sys, "platform", "darwin")
    monkeypatch.setattr(ssd_writes.subprocess, "check_output", check_output)
    monkeypatch.setattr(ssd_writes, "datetime", FixtureClock)


def test_cli_compares_the_internal_device_and_renamed_volume(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(cli, "utf8_rerun", lambda _: None)
    install_fixture(monkeypatch, 0)
    assert cli.main(["ssd-writes"]) == 0
    raw = capsys.readouterr().out
    assert "fixture-device-serial" not in raw
    assert json.loads(raw) == {
        "timestamp": "2026-12-22T00:00:00+00:00",
        "boot_id": BOOT,
        "device": {
            "disk": "disk4",
            "driver_id": 11,
            "media_id": 10,
            "bytes_written": TB,
        },
        "volumes": {
            VOLUME: {
                "name": "Work",
                "registry_id": 12,
                "data_bytes_written": TB // 2,
                "metadata_bytes_written": TB // 4,
            }
        },
    }
    baseline = tmp_path / "earlier.json"
    baseline.write_text(raw, encoding="utf-8")

    install_fixture(
        monkeypatch,
        12,
        device_bytes=2 * TB,
        data_bytes=3 * TB // 4,
        metadata_bytes=3 * TB // 8,
        disk="disk5",
        volume_disk="disk10s1",
        name="Renamed",
    )
    assert cli.main(["ssd-writes", "--compare", str(baseline)]) == 0
    result = json.loads(capsys.readouterr().out)
    assert result["volumes"][VOLUME]["name"] == "Renamed"
    assert result["comparison"] == {
        "baseline_timestamp": "2026-12-22T00:00:00+00:00",
        "elapsed_seconds": 43_200,
        "unavailable_reason": None,
        "device_tb_per_day": 2.0,
        "volumes_tb_per_day": {VOLUME: {"data": 0.5, "metadata": 0.25}},
    }


@pytest.mark.parametrize(
    ("hour", "override", "reason"),
    [
        (12, {"boot": "other-boot"}, "boot_changed"),
        (12, {"media_id": 100}, "device_changed"),
        (4, {}, "nonpositive_elapsed"),
        (3, {}, "nonpositive_elapsed"),
    ],
)
def test_rates_require_the_same_boot_and_device_and_positive_elapsed_time(
    monkeypatch: pytest.MonkeyPatch, hour: int, override: dict[str, Any], reason: str
) -> None:
    install_fixture(monkeypatch, 4)
    before = ssd_writes.capture()
    install_fixture(monkeypatch, hour, device_bytes=2 * TB, **override)
    report = ssd_writes.compare(before, ssd_writes.capture())
    assert report["unavailable_reason"] == reason
    assert report["device_tb_per_day"] is None
    assert report["volumes_tb_per_day"][VOLUME] == {"data": None, "metadata": None}


@pytest.mark.parametrize("data_bytes", [None, TB // 4])
def test_missing_and_decreasing_counters_leave_other_rates_available(
    monkeypatch: pytest.MonkeyPatch, data_bytes: int | None
) -> None:
    install_fixture(monkeypatch, 0)
    before = ssd_writes.capture()
    install_fixture(
        monkeypatch, 12, device_bytes=0, data_bytes=data_bytes, metadata_bytes=TB // 4
    )
    after = ssd_writes.capture()
    assert after["volumes"][VOLUME]["data_bytes_written"] == data_bytes
    report = ssd_writes.compare(before, after)
    assert report["device_tb_per_day"] is None
    assert report["volumes_tb_per_day"][VOLUME] == {"data": None, "metadata": 0.0}


def test_volume_counter_instance_must_match_even_if_its_uuid_matches(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    install_fixture(monkeypatch, 0)
    before = ssd_writes.capture()
    install_fixture(monkeypatch, 12, device_bytes=2 * TB, registry_id=101)
    report = ssd_writes.compare(before, ssd_writes.capture())
    assert report["device_tb_per_day"] == 2.0
    assert report["volumes_tb_per_day"][VOLUME] == {"data": None, "metadata": None}
