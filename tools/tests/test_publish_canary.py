"""`vl publish canary`: its conclusions from canned `current.json` and app logs, the previous
release it lays out, and the order of its runs with a launcher that writes what a host would.
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
from typing import Any

import pytest

from vellum_tools.publish import canary, manifest, minisign, patches, release
from vellum_tools.publish.manifest import FileEntry
from vellum_tools.publish.store import MemoryStore

MAC = "macos-arm64"
OLD = "a" * 40
NEW = "b" * 40
LIBRARY: str = manifest.LIBRARY_NAMES[MAC]


def record(message: str, uptime: int, source: str = "update", **data: Any) -> str:
    line: dict[str, Any] = {
        "time": "2026-12-13T12:00:00.000Z",
        "uptimeMs": uptime,
        "level": "info",
        "source": source,
        "message": message,
    }
    if data:
        line["data"] = data
    return json.dumps(line)


def swap_line(uptime: int, to: str = NEW) -> str:
    return record(
        canary.SWAP_REQUESTED, uptime, **{"from": OLD, "to": to, "why": "start screen"}
    )


def current(**fields: Any) -> dict[str, Any]:
    base: dict[str, Any] = {
        "format": 1,
        "current": NEW,
        "previous": OLD,
        "pending": None,
        "bad": [],
        "serial": 8,
        "channel": "public",
    }
    return {**base, **fields}


def test_the_swap_time_is_the_first_request_for_the_new_commit() -> None:
    text = "\n".join(
        [
            record("polled", 100),
            swap_line(900, to="c" * 40),
            swap_line(4200),
            swap_line(9000),
        ]
    )
    assert canary.swap_uptime(canary.read_log(text + '\n{"cut'), NEW) == 4200
    assert canary.swap_uptime(canary.read_log(record("polled", 1)), NEW) is None


def test_a_full_update_must_end_running_the_new_commit_with_nothing_pending_or_bad() -> (
    None
):
    assert canary.updated_failures(current(), NEW) == []
    assert canary.updated_failures(None, NEW) != []
    failures = canary.updated_failures(
        current(current=OLD, pending=NEW, bad=[NEW]), NEW
    )
    assert len(failures) == 3


def test_a_quit_in_the_trial_must_not_mark_the_commit_bad_or_refuse_its_manifest() -> (
    None
):
    assert (
        canary.kept_failures(current(), NEW, canary.read_log(record("polled", 5))) == []
    )
    refused = canary.read_log(
        record("refused a manifest: the version is marked bad", 300)
    )
    assert canary.kept_failures(current(bad=[NEW]), NEW, refused) == [
        f"the quit during the trial marked {NEW} bad",
        "the relaunch's updater logged: refused a manifest: the version is marked bad",
    ]
    # Another source's message with the same words is not the updater's refusal.
    other = canary.read_log(record("refused a manifest", 1, source="ui"))
    assert canary.kept_failures(current(), NEW, other) == []


def test_a_failure_report_says_the_release_is_live_and_shows_the_files() -> None:
    log = "\n".join(record(f"line {i}", i) for i in range(100))
    text = canary.report(["it broke"], json.dumps(current()), log)
    assert text.startswith("it broke\nupdate/current.json:\n")
    assert "line 99" in text and "line 59" not in text
    assert "already live" in text and "corrected build" in text


def entry(path: str, data: bytes, group: str = manifest.BASE_GROUP) -> FileEntry:
    return FileEntry(path, hashlib.sha256(data).hexdigest(), len(data), group)


FILES: dict[str, bytes] = {LIBRARY: b"old library", "data/cards.tsv": b"cards " * 100}


def publish(store: MemoryStore, serial: int, sha: str, major: int = 2) -> bytes:
    listed = [entry(p, d) for p, d in FILES.items()]
    listed.append(entry("host/Vellum.app/x", b"host", manifest.HOST_GROUP))
    m = manifest.build(
        serial=serial,
        sha=sha,
        built_at="2026-12-13T00:00:00Z",
        platform=MAC,
        interface=(major, 0),
        save_format=1,
        files=listed,
        bad=[],
    )
    body = manifest.to_bytes(m)
    patches.archive(store, m, body)
    return body


def test_the_previous_release_is_the_archived_one_before_the_newest_of_the_commit() -> (
    None
):
    store = MemoryStore()
    publish(store, 3, "c" * 40)
    body = publish(store, 4, OLD)
    publish(store, 5, NEW)
    (_, new), (found, previous) = canary.releases(store, MAC, NEW)
    assert (new.serial, previous.serial, found) == (5, 4, body)
    with pytest.raises(canary.CanaryError):
        canary.releases(store, MAC, "c" * 40)
    with pytest.raises(canary.CanaryError):
        canary.releases(store, MAC, "d" * 40)


def test_a_file_comes_from_its_compressed_copy_and_is_checked() -> None:
    from compression import zstd  # pyre-ignore[21]

    store = MemoryStore()
    data = FILES["data/cards.tsv"]
    e = entry("data/cards.tsv", data)
    store.put(f"files/{e.sha256}.zst", zstd.compress(data), "application/zstd", "")
    assert canary.fetch(store, e) == data
    store.put(f"files/{e.sha256}", b"tampered", "application/octet-stream", "")
    with pytest.raises(canary.CanaryError):
        canary.fetch(store, e)


# How long the fake host's new version takes from the swap's request to its first frame.
DRAWS_AFTER: int = 500


class FakeHost:
    """Writes what the host would: `current.json` and a log line for the swap at `swap_at`, and
    returns when the new version drew. A run that quits during the trial clears `pending`, as the
    host's clean exit does, unless `marks_bad`, which leaves it pending so that the next launch
    marks it bad, as the broken builds did."""

    def __init__(self, swap_at: int, marks_bad: bool = False) -> None:
        self.swap_at = swap_at
        self.marks_bad = marks_bad
        self.runs: list[int] = []

    def __call__(self, install: canary.Install, for_ms: int) -> tuple[int, ...]:
        self.runs.append(for_ms)
        assert install.executable.read_bytes() == b"test host"
        state = json.loads(install.current_file.read_text())
        log = install.home / "Library" / "Logs" / "com.playvellum" / canary.LOG_NAME
        log.parent.mkdir(parents=True, exist_ok=True)
        lines = []
        drew: tuple[int, ...] = ()
        if state["pending"] == NEW:
            if self.marks_bad:
                state.update(pending=None, bad=[NEW])
                lines.append(
                    record("refused a manifest: the version is marked bad", 50)
                )
            else:
                state.update(pending=None, current=NEW, previous=OLD)
        elif state["current"] == OLD and for_ms > self.swap_at:
            lines.append(swap_line(self.swap_at))
            if for_ms > self.swap_at + DRAWS_AFTER:
                drew = (DRAWS_AFTER,)
            if for_ms > self.swap_at + DRAWS_AFTER + 10000:
                state.update(current=NEW, previous=OLD)
            elif self.marks_bad:
                state.update(pending=NEW)
        with log.open("a") as f:
            f.writelines(line + "\n" for line in lines)
        install.current_file.write_text(json.dumps(state))
        # The updater may replace the app's host with the release host.
        install.executable.write_bytes(b"release host")
        return drew


def make_canary(tmp_path: Path, host: FakeHost) -> canary.Canary:
    exe = tmp_path / "built-host"
    exe.write_bytes(b"test host")
    store = MemoryStore()
    body = publish(store, 4, OLD)
    previous = manifest.parse(body)
    install = canary.Install(tmp_path / "canary", exe)
    signature = SIGNER.sign(body, f"{MAC}.json", release.system_clock())
    return canary.Canary(
        install,
        body,
        signature,
        previous,
        dict(FILES),
        NEW,
        launch=host,
        out=lambda _: None,
    )


SIGNER = release.Signer(minisign.generate())


def test_the_install_is_laid_out_as_a_thin_app_after_its_first_launch(
    tmp_path: Path,
) -> None:
    c = make_canary(tmp_path, FakeHost(5000))
    c.reset()
    resources = c.install.app / "Contents" / "Resources"
    assert sorted(p.name for p in resources.iterdir()) == ["host-version.json"]
    assert json.loads((resources / "host-version.json").read_text()) == {
        "commit": OLD,
        "serial": 4,
    }
    update = c.install.update
    version = update / "versions" / OLD
    for path, data in FILES.items():
        assert (
            update / "store" / hashlib.sha256(data).hexdigest()
        ).read_bytes() == data
        assert (version / path).read_bytes() == data
    assert not (version / "host").exists()
    assert (version / "manifest.json").read_bytes() == c.body
    public = SIGNER.secret.public()
    minisign.verify(public, c.body, (version / "manifest.sig").read_bytes())
    current = c.install.current()
    assert current == canary.fresh_current(c.previous, c.body)
    assert current is not None
    assert current["accepted"]["manifest"] == hashlib.sha256(c.body).hexdigest()


def test_a_good_release_passes_both_runs_and_the_quit_lands_inside_the_trial(
    tmp_path: Path,
) -> None:
    host = FakeHost(swap_at=6000)
    c = make_canary(tmp_path, host)
    c.run()
    assert host.runs == [
        canary.RUN_MS,
        6000 + canary.QUIT_AFTER_SWAP_MS,
        canary.RELAUNCH_MS,
    ]
    assert f"{NEW[:12]} drew {DRAWS_AFTER} ms after the swap" in c.lines[-1]
    assert "inside its trial" in c.lines[-1]


def test_the_quitting_run_is_lengthened_until_the_swap_comes_first(
    tmp_path: Path,
) -> None:
    host = FakeHost(swap_at=6000)
    c = make_canary(tmp_path, host)
    c.quit_in_trial(swapped=1000)
    assert host.runs == [4000, 4000 + canary.LENGTHEN_MS, canary.RELAUNCH_MS]


def test_a_release_marked_bad_after_a_quit_in_its_trial_fails(tmp_path: Path) -> None:
    c = make_canary(tmp_path, FakeHost(swap_at=6000, marks_bad=True))
    with pytest.raises(canary.CanaryError) as failed:
        c.run()
    text = str(failed.value)
    assert f"marked {NEW} bad" in text and "refused a manifest" in text
    assert "already live" in text


def test_a_quit_after_the_trial_ended_fails(tmp_path: Path) -> None:
    host = FakeHost(swap_at=6000)
    c = make_canary(tmp_path, host)
    with pytest.raises(canary.CanaryError) as failed:
        c.quit_in_trial(
            swapped=6000 + DRAWS_AFTER + 10000 - canary.QUIT_AFTER_SWAP_MS + 1
        )
    assert "trial ended before the quit" in str(failed.value)


def test_a_quit_before_the_new_version_drew_is_lengthened(tmp_path: Path) -> None:
    host = FakeHost(swap_at=6000)
    c = make_canary(tmp_path, host)
    c.quit_in_trial(swapped=6000 - canary.QUIT_AFTER_SWAP_MS + 100)
    assert host.runs == [6100, 6100 + canary.LENGTHEN_MS, canary.RELAUNCH_MS]


def test_a_release_that_never_arrives_fails_the_full_update(tmp_path: Path) -> None:
    c = make_canary(tmp_path, FakeHost(swap_at=canary.RUN_MS + 1))
    with pytest.raises(canary.CanaryError) as failed:
        c.run()
    assert "no swap" in str(failed.value)
