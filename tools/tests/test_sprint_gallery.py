"""`just sprint gallery`, over a made-up repository, with films that are not drawn."""

from __future__ import annotations

import json
import subprocess
from datetime import datetime
from pathlib import Path

from vellum_tools.sprint import gallery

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


def record(
    name: str,
    level: str,
    recording: str,
    note: str = "",
    interactions: list[dict[str, object]] | None = None,
) -> dict[str, str]:
    contents = {
        "name": name,
        "level": level,
        "note": note,
        "shown": [{"recording": recording, "from": "start", "to": "end"}],
        "interactions": interactions or [],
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


def interaction(
    name: str, verdict: str, arena: list[dict[str, str]], unknown: str | None = None
) -> dict[str, object]:
    return {
        "name": name,
        "verdict": verdict,
        "exception": None,
        "convention": None,
        "unknown": unknown,
        "arena": arena,
        "vellum": [
            {"recording": "old", "at": "prompt:1", "seat": "you"},
            {"recording": "old", "at": "prompt:2", "seat": "opponent"},
        ],
    }


def test_each_interaction_shows_its_verdict_and_arena_beside_vellum(
    tmp_path: Path,
) -> None:
    repo: Path = repository(tmp_path / "repo")
    seen = {
        "recording": "abc",
        "from": "1:02",
        "to": "1:04.5",
        "seat": "opponent",
        "shows": "the card at the right",
    }
    commit(
        repo,
        "2027-01-08T12:00:00-08:00",
        record(
            "crew",
            "family",
            "old",
            interactions=[
                interaction("choose who crews", "match", [seen]),
                interaction("take back", "evidence-missing", [], "What Cancel does."),
            ],
        ),
    )
    drawn: list[tuple[str, str, str]] = []

    def watched(tree: Path, shown: gallery.Shown, layout: str, folder: Path) -> int:
        drawn.append((shown.start, shown.end, shown.seat))
        return 8

    def arena(moment: gallery.Moment, folder: Path) -> int:
        assert (moment.recording, moment.seconds) == ("abc", 2.5)
        return 8

    scratch = tmp_path / "scratch"
    scratch.mkdir()
    text = gallery.make(
        repo, SINCE, scratch, WEEK, watched, encode, arena_shooter=arena
    )
    crew = text[text.index("<h2>crew") : text.index("<h2>adapt")]
    matched = crew[crew.index("choose who crews: match") : crew.index("take back")]
    assert matched.count("<img ") == 2
    assert matched.index("Arena, opponent") < matched.index("Vellum, opponent")
    assert ("prompt:2", "+2500ms", "opponent") in drawn
    alone = crew[crew.index("take back: evidence-missing") :]
    assert alone.count("<figure>") == 1
    assert "Arena" not in alone
    missing = text[text.index("<h2>Evidence missing") :]
    assert "<li>crew, take back: What Cancel does.</li>" in missing


def test_a_turn_begins_at_its_banner() -> None:
    steps = [
        {"view": 6, "beat": 0, "step": 1, "case": "turn banner"},
        {"view": 7, "beat": 0, "step": 0, "case": "draw"},
        {"view": 19, "beat": 0, "step": 1, "case": "turn banner"},
    ]
    printed = "just client timeline x\n" + "\n".join(json.dumps(s) for s in steps)
    assert gallery.banner(printed, 2) == "step:19.0.1"


def test_the_critic_failures_and_arena_ideas_of_the_week() -> None:
    period = gallery.Period(SINCE, gallery.since_date("2027-01-11"))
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
