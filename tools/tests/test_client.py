"""`just client` lists its commands, and each command describes itself."""

from __future__ import annotations

import argparse
import tomllib
from pathlib import PurePath

import pytest

from vellum_tools import paths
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


def test_client_clippy_rechecks_only_compile_inputs() -> None:
    """A replay hashes the product's inputs as well as the family's for each package."""
    manifest = tomllib.loads((paths.REPO / "ignite/checks/client.toml").read_text())
    product = manifest["product"]["client-clippy"]
    family = manifest["family"]["client-clippy"]
    assert "client-clippy" in family["needs"]
    assert "client-clippy" not in family["list_needs"]
    assert "crate-closure" in product["inputs"]

    # Classify new JSON files here so a file embedded by a new target cannot go unnoticed.
    runtime = {
        "autoplay-seeds.json",
        "budgets.json",
        "camera-fit.json",
        "fixtures.json",
        "frame-calibration.json",
        "frame-limit-sample.json",
        "levels.json",
        "motion-recordings.json",
        "prompt-words.json",
        "screens.json",
        "type-style-literals.json",
    }
    for file in (paths.REPO / "data/client").glob("*.json"):
        if file.name not in runtime:
            assert file.relative_to(paths.REPO).as_posix() in product["inputs"]
    assert "data/deck-printings.csv" in product["inputs"]
    assert "data/ui-conventions.json" in product["inputs"]

    inputs = [*product["inputs"], *family["inputs"]]
    for path in [
        *(f"data/client/{name}" for name in runtime),
        "data/client/corpus.txt",
        "data/client/conventions/settled.json",
        "docs/sample-decks/legacy-jeskai-control.txt",
    ]:
        assert not any(PurePath(path).match(pattern) for pattern in inputs), path


def test_interface_names_keep_the_inspectors_variant_order_and_windows(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    from vellum_tools.ignite import client

    # A story may have no pseudo-locale tests. A variant may use fewer windows.
    names: list[str] = [
        "story/example/view/you/1440x900",
        "sample/you/1440x900",
        "sample/you/375x647",
        "sample/you/375x647/doubled",
        "sample/you/375x647/japanese",
        "sample/you/1440x900/@150",
    ]
    calls: list[list[str]] = []

    def listing(arguments: list[str]) -> str:
        calls.append(arguments)
        return "".join(f"client:{name}\n" for name in names)

    monkeypatch.setattr(client, "client_text", listing)
    assert client.test_names() == names
    assert calls == [["test", "--list", "--variants", "doubled,japanese,@150"]]
