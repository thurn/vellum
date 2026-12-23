"""`just client spec`: a card's spec moments from each seat, with the `just client` programs stubbed."""

import json
import subprocess

import pytest

from vellum_tools import specs
from vellum_tools.client import spec

CHECK = "1 test, 0 faults in 0.1s"


def moment(recording: str, seat: str, layout: str | None) -> dict[str, object]:
    tree = "\n".join(f"line {n}" for n in range(60))
    return {
        "card": recording.split("/")[0],
        "recording": recording,
        "seat": seat,
        "layout": layout,
        "info": {"code": 0, "text": 'x: 1 views\nprompt:1  5ms  button "Next"\n'},
        "trees": [{"at": "prompt:1", "code": 0, "text": tree}],
        "check": {"code": 0, "text": CHECK},
    }


def stub(
    monkeypatch: pytest.MonkeyPatch, moments: list[dict[str, object]] | None = None
) -> list[list[str]]:
    ran: list[list[str]] = []

    def run(command: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        arguments = command[command.index("client") + 1 :]
        ran.append(arguments)
        text = (
            json.dumps({"moments": moments or []})
            if arguments[0] == "describe"
            else "wrote /tmp/film.png (12 frames)"
        )
        return subprocess.CompletedProcess(command, 0, stdout=text)

    monkeypatch.setattr(spec.subprocess, "run", run)
    monkeypatch.setattr(specs, "resolve", lambda names: [n.lower() for n in names])
    monkeypatch.setattr(specs, "implemented", lambda: {"counterspell", "island"})
    return ran


def test_several_cards_are_described_by_one_command(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    ran = stub(
        monkeypatch,
        [
            moment("counterspell/a", "you", "desktop"),
            moment("island/a", "opponent", "phone"),
        ],
    )
    assert spec.main_for(["Counterspell", "Island", "--layout", "both"]) == 0
    assert ran == [
        [
            "describe",
            "counterspell",
            "island",
            "--seats=you,opponent",
            "--layouts=desktop,phone",
        ]
    ]
    out = capsys.readouterr().out
    assert "## island/a --seat opponent --layout phone" in out
    assert "... 20 more lines" in out and f"no fault: {CHECK}" in out


def test_a_moment_and_seat_narrow_the_recordings_and_film_draws_them(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    ran = stub(monkeypatch, [moment("counterspell/b", "you", "phone")])
    arguments = ["counterspell", "b", "--seat", "you", "--layout", "phone", "--film"]
    assert spec.main_for(arguments) == 0
    assert ran[0] == [
        "describe",
        "counterspell",
        "--seats=you",
        "--layouts=phone",
        "--moment=b",
    ]
    assert ran[1:] == [
        [
            "film",
            "counterspell/b",
            "--seat",
            "you",
            "--layout",
            "phone",
            "--frames",
            "12",
        ]
    ]
    assert "wrote /tmp/film.png" in capsys.readouterr().out


def test_a_card_with_no_moment_is_named(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    stub(monkeypatch, [moment("island/a", "you", None)])
    assert spec.main_for(["counterspell", "island"]) == 2
    assert "no moments of counterspell" in capsys.readouterr().err


def test_a_misspelt_card_exits_2_naming_the_nearest(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    stub(monkeypatch)
    monkeypatch.undo()
    monkeypatch.setattr(specs, "implemented", lambda: {"counterspell"})
    monkeypatch.setattr(specs, "nearest", lambda name, specced: ["Counterspell"])
    assert spec.main_for(["countrspell"]) == 2
    assert "nearest specced: Counterspell" in capsys.readouterr().err
