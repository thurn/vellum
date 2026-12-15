"""`just client` lists its commands, and each command describes itself."""

from __future__ import annotations

import argparse

import pytest

from vellum_tools.client import cli as client_cli


def test_b3d_lists_its_commands_and_names_the_nearest_unknown_one(
    capsys: pytest.CaptureFixture[str],
) -> None:
    assert client_cli.main([]) == 0
    listed = capsys.readouterr().out.splitlines()
    assert listed[0] == "just client"
    assert any(line.split()[:1] == ["gate"] for line in listed)
    assert client_cli.main(["gaet"]) == client_cli.USAGE
    assert "'gate'" in capsys.readouterr().err


def test_client_help_prints_examples(capsys: pytest.CaptureFixture[str]) -> None:
    for command in client_cli.COMMANDS:
        if command.passthrough:
            continue
        with pytest.raises(SystemExit) as exited:
            client_cli.main([command.name, "--help"])
        assert exited.value.code == 0, command.name
        shown = capsys.readouterr().out
        _, heading, examples = shown.partition("\nexamples:\n")
        assert heading, command.name
        expected = [
            f"{example} {description}".split()
            for example, description in command.examples
        ]
        assert [
            line.split() for line in examples.splitlines()
        ] == expected, command.name


def test_clippy_builds_in_its_own_target_directory(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    seen: list[dict[str, str] | None] = []
    monkeypatch.setattr(
        client_cli.cargo, "run", lambda arguments, env=None: seen.append(env) or 0
    )
    assert client_cli.run_clippy(argparse.Namespace()) == 0
    env = seen[0]
    assert env is not None
    assert env["CARGO_TARGET_DIR"] == str(client_cli.CLIPPY_TARGET)
