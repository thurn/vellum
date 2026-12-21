"""Two machines as two home folders: `ssh` to one runs the command in its home, so the real
remote commands copy the files."""

import argparse
import json
import os
import subprocess
from pathlib import Path

import pytest

from vellum_tools import video, video_fleet

ARGS = argparse.Namespace()
# A name with what a shell would read as its own.
FILE = 'It\'s a $draft ｜ "Trophy" [abc123def45].webm'


def recording(home: Path, file: str, *, indexed: bool = True) -> None:
    (home / "Movies/arena").mkdir(parents=True, exist_ok=True)
    (home / "Movies/arena" / file).write_bytes(b"0123456789")
    out = home / "arena" / video.video_id(Path(file))
    for folder in ("shots", "film"):
        (out / folder).mkdir(parents=True, exist_ok=True)
        (out / folder / "a.jpg").write_bytes(b"jpg")
    if indexed:
        (out / "timeline.txt").write_text("0:01 turn\n")


@pytest.fixture
def homes(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> tuple[Path, Path]:
    mac: Path = tmp_path / "jarvis"
    here: Path = tmp_path / "cygnus"
    mac.mkdir()
    here.mkdir()

    def ssh(host: str, command: str) -> list[str]:
        if host != "jarvis":
            return ["sh", "-c", "echo off >&2; exit 255"]
        return ["env", f"HOME={mac}", "sh", "-c", f"cd && {command}"]

    monkeypatch.setattr(video_fleet, "ssh", ssh)
    monkeypatch.setattr(video_fleet, "RESERVE", 0)
    become(monkeypatch, here)
    return mac, here


def become(monkeypatch: pytest.MonkeyPatch, home: Path) -> None:
    monkeypatch.setattr(video, "MOVIES", home / "Movies/arena")
    monkeypatch.setenv(video.ARENA_ENV, str(home / "arena"))
    monkeypatch.setattr(video_fleet, "machine", lambda: home.name)


def test_pull_copies_whole_recordings_and_reports_them(
    homes: tuple[Path, Path],
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    mac, here = homes
    recording(mac, FILE)
    recording(mac, "Being indexed [xyz123def45].webm", indexed=False)
    assert video_fleet.pull(ARGS) == 0, "multivac being off is not a failure"
    assert (here / "Movies/arena" / FILE).read_bytes() == b"0123456789"
    index = here / "arena/abc123def45"
    assert [f.name for f in index.iterdir()] == ["timeline.txt"], "no images"
    assert video_fleet.held() == {"abc123def45"}, "an unfinished index is not copied"

    capsys.readouterr()
    become(monkeypatch, mac)
    recording(mac, "Newer [new123def45].webm")
    video_fleet.fleet(ARGS)
    printed = capsys.readouterr().out
    assert "cygnus: lacks new123def45, 0 minutes ago" in printed
    assert "multivac: has not reported here" in printed


def test_pull_deletes_old_shots_that_the_video_can_give_again(
    homes: tuple[Path, Path],
) -> None:
    _, here = homes
    recording(here, FILE)
    shots = here / "arena/abc123def45/shots"
    (shots / "new.jpg").write_bytes(b"jpg")
    orphan = here / "arena/novideo1234/shots/a.jpg"
    orphan.parent.mkdir(parents=True)
    orphan.write_bytes(b"jpg")
    for old in (shots / "a.jpg", orphan):
        os.utime(old, (0, 0))
    assert video_fleet.pull(ARGS) == 0
    assert [f.name for f in shots.iterdir()] == ["new.jpg"]
    assert orphan.is_file()
    assert (shots.parent / "film/a.jpg").is_file()


def test_an_interrupted_copy_goes_on_where_it_stopped(
    homes: tuple[Path, Path],
) -> None:
    mac, here = homes
    recording(mac, FILE)
    part = here / "Movies/arena/.incoming" / FILE
    part.parent.mkdir(parents=True)
    part.write_bytes(b"ABCD")
    assert video_fleet.pull(ARGS) == 0
    assert (here / "Movies/arena" / FILE).read_bytes() == b"ABCD456789"


def test_a_full_disk_is_reported_and_copies_nothing(
    homes: tuple[Path, Path], monkeypatch: pytest.MonkeyPatch
) -> None:
    mac, here = homes
    recording(mac, FILE)
    monkeypatch.setattr(video_fleet, "RESERVE", 1 << 60)
    assert video_fleet.pull(ARGS) == 0
    assert video_fleet.held() == set()
    record = json.loads((mac / "arena/.machines/cygnus.json").read_text())
    assert record["note"] == "no room for abc123def45"


def retire(*names: str) -> int:
    return video_fleet.retire(argparse.Namespace(video=list(names)))


def test_a_retired_video_goes_from_every_machine_and_leaves_its_index_and_cited_shots(
    homes: tuple[Path, Path],
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    mac, here = homes
    recording(mac, FILE)
    recording(mac, "Kept [keep23def45].webm")
    assert video_fleet.pull(ARGS) == 0
    assert retire("abc123def45") == 1, "only a Mac that the others copy retires one"
    assert (here / "Movies/arena" / FILE).is_file()

    become(monkeypatch, mac)
    monkeypatch.setattr(video_fleet, "cited", lambda name: ["1:02.5"])

    def ffmpeg(*args: str) -> None:
        Path(args[-1]).write_bytes(b"cut")

    monkeypatch.setattr(video, "ffmpeg", ffmpeg)
    assert retire("abc123def45", "missing") == 1, "a wrong id deletes nothing"
    assert (mac / "Movies/arena" / FILE).is_file()
    assert retire("abc123def45") == 0
    assert not (mac / "Movies/arena" / FILE).exists()
    assert (mac / "Movies/arena/Kept [keep23def45].webm").is_file()
    assert (mac / "arena/abc123def45/timeline.txt").is_file()
    video_fleet.fleet(ARGS)
    assert "still holds the retired abc123def45" in capsys.readouterr().out

    become(monkeypatch, here)
    assert video_fleet.pull(ARGS) == 0
    assert not (here / "Movies/arena" / FILE).exists()
    index = here / "arena/abc123def45"
    assert (index / "timeline.txt").is_file()
    shot = "shots/" + video.shot_name(62.5)
    assert (index / shot).read_bytes() == b"cut"
    assert video.cut_shot("keep23def45", "shots/0-01.0.jpg").is_file()

    # A Mac that still has the video gives it to nobody, until someone adds it again.
    recording(mac, FILE)
    assert video_fleet.pull(ARGS) == 0
    assert video_fleet.held() == {"keep23def45"}
    become(monkeypatch, mac)
    video_fleet.restored("abc123def45")
    become(monkeypatch, here)
    assert video_fleet.pull(ARGS) == 0
    assert video_fleet.held() == {"abc123def45", "keep23def45"}


def test_cited_moments_are_found_in_text_and_json(tmp_path: Path) -> None:
    (tmp_path / "a.rs").write_text(
        "// `abc123def45` at 51:13.0 (victory) and\n// 1:02:03.\n"
    )
    (tmp_path / "b.json").write_text(
        json.dumps({"x": [{"time": "4:05", "note": "9", "recording": "abc123def45"}]})
    )
    (tmp_path / "c.txt").write_text("other123456 7:07\n")
    for command in (["init", "-q"], ["add", "."]):
        subprocess.run(["git", "-C", str(tmp_path), *command], check=True)
    assert video_fleet.cited("abc123def45", tmp_path) == ["4:05", "51:13.0", "1:02:03"]
