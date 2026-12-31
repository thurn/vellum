"""`just sprint gallery`, over a made-up repository, with films that are not drawn."""

from __future__ import annotations

import json
import subprocess
from datetime import datetime
from pathlib import Path

from vellum_tools.sprint import gallery, report

SINCE: datetime = gallery.since_date("2027-01-04")
WEEK: gallery.Week = gallery.Week("Day 7", (), None)


def commit(repo: Path, at: str, files: dict[str, str]) -> None:
    for name, contents in files.items():
        path = repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents)
    env = {"GIT_COMMITTER_DATE": at, "GIT_AUTHOR_DATE": at, "PATH": "/usr/bin:/bin"}
    identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    for command in (["add", "-A"], [*identity, "commit", "-qm", "x", "--no-verify"]):
        subprocess.run(["git", *command], cwd=repo, env=env, check=True)


def record(name: str, level: str, recording: str, note: str = "") -> dict[str, str]:
    contents = {
        "name": name,
        "level": level,
        "note": note,
        "shown": [{"recording": recording, "from": "start", "to": "end"}],
    }
    return {f"data/client/mechanics/{name}.json": json.dumps(contents)}


def repository(root: Path) -> Path:
    """Two records and the recording `old` exist before the date. After it, a quiet record,
    then two signature records are added, and one of the earlier records changes."""
    subprocess.run(["git", "init", "-q", str(root)], check=True)
    commit(
        root,
        "2027-01-01T12:00:00-08:00",
        {
            "data/client/corpus.txt": "old\n",
            "data/client/fixtures.json": '{"fixtures": []}',
            **record("crew", "family", "old"),
            **record("untouched", "signature", "old"),
        },
    )
    commit(root, "2027-01-05T12:00:00-08:00", record("adapt", "quiet", "old"))
    commit(
        root,
        "2027-01-06T12:00:00-08:00",
        {
            "data/client/corpus.txt": "old\nfresh\n",
            **record("void", "signature", "fresh"),
        },
    )
    commit(
        root,
        "2027-01-07T12:00:00-08:00",
        {
            **record("earthbend", "signature", "old"),
            **record("crew", "family", "old", "changed"),
        },
    )
    return root


def shoot(tree: Path, shown: gallery.Shown, layout: str, folder: Path) -> int:
    return 40 if shown.recording == "old" else 8


def encode(folder: Path, count: int) -> tuple[str, bytes]:
    return "image/webp", b"x" * (count * 1000)


def test_changed_mechanics_are_chosen_with_signature_ones_first(tmp_path: Path) -> None:
    repo: Path = repository(tmp_path / "repo")
    found = gallery.chosen(repo, gallery.revision_before(repo, SINCE))
    assert [m.name for m in found] == ["void", "earthbend", "crew", "adapt"]


def test_a_recording_that_did_not_exist_shows_new(tmp_path: Path) -> None:
    repo: Path = repository(tmp_path / "repo")
    trees: list[tuple[str, bool]] = []

    def watched(tree: Path, shown: gallery.Shown, layout: str, folder: Path) -> int:
        trees.append((shown.recording, tree == repo))
        return shoot(tree, shown, layout, folder)

    scratch = tmp_path / "scratch"
    scratch.mkdir()
    text = gallery.make(repo, SINCE, scratch, WEEK, watched, encode)
    void = text[text.index("<h2>void") : text.index("<h2>earthbend")]
    assert void.count("<p>new</p>") == 2
    assert void.count("<img ") == 2
    assert ("fresh", False) not in trees
    assert ("old", False) in trees
    assert not (scratch / "before").exists()
    assert "shortened" not in text


def test_a_page_that_is_too_large_has_its_longest_films_cut(tmp_path: Path) -> None:
    repo: Path = repository(tmp_path / "repo")
    scratch = tmp_path / "scratch"
    scratch.mkdir()
    text = gallery.make(repo, SINCE, scratch, WEEK, shoot, encode, limit=150_000)
    assert len(text.encode()) <= 150_000
    assert "The longest films are shortened" in text
    assert "shortened from 2.7 s to" in text
    # The short films of the new recording keep every frame.
    void = text[text.index("<h2>void") : text.index("<h2>earthbend")]
    assert "shortened" not in void


def test_the_critic_failures_and_arena_ideas_of_the_week() -> None:
    period = report.Period(SINCE, gallery.since_date("2027-01-11"))
    lines = [
        {"mechanic": "crew", "round": 1, "scores": {"1": "pass", "3": "fail"}},
        {"mechanic": "void", "round": 1, "scores": {"1": "pass"}},
    ]
    assert gallery.failures(lines) == ("crew, round 1: failed question 3",)
    ticket = {
        "labels": ["sprint:design"],
        "comments": [
            {"text": "arena-idea: too old", "at": "2027-01-01T12:00:00-08:00"},
            {"text": "Done.\narena-idea: show odds", "at": "2027-01-05T12:00:00-08:00"},
        ],
    }
    assert gallery.ideas([ticket], period) == ("show odds",)
