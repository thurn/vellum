"""`just client spec`: a card's spec moments from each seat, with the `just client` programs stubbed."""

import json
import subprocess
import zlib
from pathlib import Path

import pytest

from vellum_tools import specs
from vellum_tools.client import pack, spec, spec_films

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
    monkeypatch.setattr(spec, "renderer_digest", lambda: "renderer")
    monkeypatch.delenv(pack.PACK_ENV, raising=False)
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
        ["record", "--cards", "counterspell"],
        [
            "film",
            "counterspell/b",
            "--seat",
            "you",
            "--layout",
            "phone",
            "--frames",
            "12",
        ],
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


def write_pack(path: Path, recordings: dict[str, bytes]) -> None:
    """A pack of `recordings` from seat 0, as `pack.read` reads it (lengths under 128)."""
    data = bytes([pack.VERSION, len(recordings)])
    for name, messages in recordings.items():
        deflated = zlib.compress(messages, wbits=-15)
        data += bytes([len(name)]) + name.encode()
        data += bytes([0, 1, 0, len(deflated)]) + deflated
    path.write_bytes(data)


class Renderer:
    """A stub of `just client`, whose `film` writes a picture unless told to stop or fail."""

    def __init__(self, directory: Path) -> None:
        self.directory = directory
        self.drawn: list[str] = []
        self.interrupted: str | None = None
        self.failing: str | None = None

    def run(self, arguments: list[str]) -> tuple[int, str]:
        if arguments[0] == "record":
            return 0, f"{self.directory / 'pack.bin'}\n"
        if arguments[0] == "describe":
            found = [moment(f"island/{n}", "you", None) for n in "abc"]
            return 0, json.dumps({"moments": found})
        recording = arguments[1]
        picture = self.directory / f"{recording.replace('/', '-')}.png"
        if recording == self.interrupted:
            picture.write_bytes(b"part")
            raise KeyboardInterrupt
        if recording == self.failing:
            return 1, "no GPU"
        self.drawn.append(recording)
        picture.write_bytes(b"whole")
        return 0, f"wrote {picture} (1x1 px)\n"


def test_a_retry_after_an_interruption_draws_only_missing_or_changed_films(
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    tmp_path: Path,
) -> None:
    stub(monkeypatch)
    renderer: Renderer = Renderer(tmp_path)
    monkeypatch.setattr(spec, "run_client", renderer.run)
    recordings = {f"island/{n}": b"messages" for n in "abc"}
    write_pack(tmp_path / "pack.bin", recordings)

    def film() -> tuple[int, list[str], str]:
        renderer.drawn = []
        code = spec.main_for(["island", "--seat", "you", "--film"])
        return code, renderer.drawn, capsys.readouterr().out

    renderer.interrupted = "island/b"
    with pytest.raises(KeyboardInterrupt):
        film()
    assert "island-a.png" in capsys.readouterr().out
    renderer.interrupted = None
    code, drawn, resumed = film()
    assert (code, drawn) == (0, ["island/b", "island/c"])
    assert all(f"island-{n}.png" in resumed for n in "abc")
    assert film() == (0, [], resumed)

    (tmp_path / "island-a.png").write_bytes(b"cut sho")
    assert film()[1] == ["island/a"]
    write_pack(tmp_path / "pack.bin", recordings | {"island/c": b"changed"})
    assert film()[1] == ["island/c"]
    monkeypatch.setattr(spec, "renderer_digest", lambda: "another")
    renderer.failing = "island/b"
    assert film()[:2] == (1, ["island/a", "island/c"])
    assert film()[:2] == (1, [])


def test_the_renderers_digest_follows_its_sources_and_not_what_is_built(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("VELLUM_CLIENT_SCANS", str(tmp_path / "scans"))
    (tmp_path / "client" / "target").mkdir(parents=True)
    source = tmp_path / "client" / "lib.rs"
    source.write_text("one")
    before = spec_films.renderer_digest(tmp_path)
    (tmp_path / "client" / "target" / "built").write_text("x")
    assert spec_films.renderer_digest(tmp_path) == before
    source.write_text("two")
    assert spec_films.renderer_digest(tmp_path) != before
