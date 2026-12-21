import argparse
import json
import subprocess
from pathlib import Path

import pytest

from vellum_tools import video, video_source


def test_a_youtube_address_or_an_id_names_a_video() -> None:
    for text in (
        "vE0eJs3idyM",
        "https://www.youtube.com/watch?v=vE0eJs3idyM&t=30s",
        "https://www.youtube.com/watch?list=PL1&v=vE0eJs3idyM",
        "https://youtu.be/vE0eJs3idyM?si=x",
        "https://www.youtube.com/live/vE0eJs3idyM",
    ):
        assert video_source.youtube_id(text) == "vE0eJs3idyM"
    with pytest.raises(video.VideoError):
        video_source.youtube_id("--exec=x")


def test_candidates_are_finished_videos_of_the_length_asked_for_once_each() -> None:
    def entry(name: str, minutes: float, live: str | None = None) -> video_source.Info:
        return {"id": name, "duration": minutes * 60, "live_status": live, "title": "T"}

    results = [
        entry("good", 60),
        entry("short", 2),
        entry("long", 300),
        entry("live", 60, "is_live"),
        entry("good", 60),
        entry("-old", 30),
        {"id": "unknown", "duration": None},
    ]
    lines = video_source.candidates(results, 10, 150, {"old"})
    assert [line.split()[:3] for line in lines] == [
        ["good", "-", "1:00:00"],
        ["-old", "have", "30:00"],
    ]


def test_add_downloads_and_indexes_only_what_is_missing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(video, "MOVIES", tmp_path / "movies")
    monkeypatch.setenv(video.ARENA_ENV, str(tmp_path / "arena"))
    monkeypatch.setattr(video_source.sys, "platform", "darwin")
    downloads: list[str] = []
    indexed: list[str] = []

    def yt_dlp(*args: str, timeout: float | None = None) -> str:
        name = args[-1].removeprefix(video_source.WATCH)
        if name == "brokenvideo":
            raise video.VideoError("gone")
        downloads.append(name)
        template = Path(args[args.index("-o") + 1])
        (template.parent / f"A draft [{name}].webm").write_bytes(b"video")
        return ""

    def index_one(source: str, _: argparse.Namespace) -> int:
        out = video.root() / video.video_id(Path(source))
        out.mkdir(parents=True)
        (out / "timeline.txt").write_text("")
        indexed.append(out.name)
        return 0

    monkeypatch.setattr(video_source, "yt_dlp", yt_dlp)
    monkeypatch.setattr(video, "index_one", index_one)
    args = argparse.Namespace(video=["brokenvideo", "vE0eJs3idyM"])
    assert video_source.add(args) == 1, "one failed"
    assert (tmp_path / "movies" / "A draft [vE0eJs3idyM].webm").read_bytes() == b"video"
    assert video_source.add(argparse.Namespace(video=["vE0eJs3idyM"])) == 0
    assert downloads == indexed == ["vE0eJs3idyM"]


def test_a_failed_yt_dlp_says_to_update_it(monkeypatch: pytest.MonkeyPatch) -> None:
    def run(argv: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        return subprocess.CompletedProcess[str](argv, 1, "", "HTTP Error 403")

    monkeypatch.setattr(video_source.subprocess, "run", run)
    with pytest.raises(video.VideoError, match="(?s)update yt-dlp.*403"):
        video_source.yt_dlp("-J", json.dumps("x"))
