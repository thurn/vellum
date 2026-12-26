"""`python -m vellum_tools.card_rustfmt`, the engine's part of `just fmt`."""

import subprocess
from pathlib import Path

import pytest

from vellum_tools import card_rustfmt


@pytest.mark.parametrize("failing", [False, True])
def test_every_card_file_is_formatted_in_short_commands(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, failing: bool
) -> None:
    folder = tmp_path / "cards" / "cards_2021_h2" / "mid"
    folder.mkdir(parents=True)
    names = [f"a_card_with_quite_a_long_name_{i}.rs" for i in range(1001)]
    for name in names:
        (folder / name).touch()
    monkeypatch.chdir(tmp_path)
    commands: list[list[str]] = []

    def run(command: list[str], check: bool) -> subprocess.CompletedProcess[bytes]:
        commands.append(command)
        failed = failing and any(part.endswith("_0.rs") for part in command)
        return subprocess.CompletedProcess(command, 1 if failed else 0)

    monkeypatch.setattr(card_rustfmt.subprocess, "run", run)
    assert card_rustfmt.rustfmt_step("--check") == (1 if failing else 0)
    assert commands[0] == ["cargo", "fmt", "--all", "--check"]
    formatted = [Path(p).name for c in commands[1:] for p in c if p.endswith(".rs")]
    assert sorted(formatted) == sorted(names)
    # Windows allows 32,767 characters in a command line.
    assert all("--check" in c and len(" ".join(c)) < 32_767 for c in commands[1:])
