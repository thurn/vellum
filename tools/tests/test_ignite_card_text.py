"""Test the files read and subprocesses launched by the card-text checks."""

import json
import subprocess
import tomllib
from collections.abc import Callable
from pathlib import Path
from unittest.mock import patch

import pytest

from vellum_tools import (
    card_files,
    card_header,
    card_store,
    card_text,
    paths,
    render_diff,
)
from vellum_tools.ignite import card_text as card_text_checks
from vellum_tools.ignite import rust


def test_card_text_narrow_and_full_runs_agree(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cards = tmp_path / "cards"
    directory = cards / "c" / "m20"
    directory.mkdir(parents=True)
    records = {
        "alpha": ("Alpha", ["Alpha"], ["Draw a card."]),
        "beta": ("Beta", ["Beta"], ["Draw a card."]),
        "gamma": ("Gamma // Delta", ["Gamma", "Delta"], ["Flying.", "Trample."]),
    }
    lines: list[bytes] = []
    rendered: dict[str, card_store.Json] = {}
    for stem, (name, faces, texts) in records.items():
        record: card_store.Json = {
            "name": name,
            "scryfall_id": stem,
            "first_set": "m20",
            "faces": [{"name": f, "oracle_text": t} for f, t in zip(faces, texts)],
        }
        (directory / f"{stem}.rs").write_text(
            card_header.header(record), encoding="utf-8"
        )
        lines.append(card_store.line("card", name, record))
        rendered[name] = {
            "name": faces[0],
            "faces": [
                {"name": f, "text": "Draw one card." if stem == "beta" else t}
                for f, t in zip(faces, texts)
            ],
        }
    lines.append(
        card_store.line(
            "card", "Gamma", {"alias": "Gamma // Delta", "scryfall_id": "gamma"}
        )
    )
    store = tmp_path / "card-store.tsv"
    card_store.write(store, lines)
    allowlist = tmp_path / "allowlist.json"
    pin = {"reason": "wording", "note": "n", "diff": []}
    allowlist.write_text(
        json.dumps({"Gone": pin, "Gamma // Delta": pin}), encoding="utf-8"
    )
    monkeypatch.setattr(card_files, "CARDS", cards)
    monkeypatch.setattr(card_store, "STORE", store)
    monkeypatch.setattr(card_text, "ALLOWLIST", allowlist)
    binary = tmp_path / "vellum_scenario"
    binary.write_bytes(b"first build")
    monkeypatch.setattr(paths, "built_program", lambda *_args: binary)
    monkeypatch.setattr(card_text_checks, "RENDER_CACHE", tmp_path / "renders.json")

    def unexpected_scan(*_args: object) -> None:
        pytest.fail("the runner scanned the card filenames or the card store's names")

    monkeypatch.setattr(card_files, "files", unexpected_scan)
    monkeypatch.setattr(card_store.Store, "names", unexpected_scan)
    reads: list[str] = []
    real_read: Callable[..., str] = Path.read_text

    def read(path: Path, *args: object, **kwargs: object) -> str:
        if path.suffix == ".rs":
            reads.append(path.name)
        return real_read(path, *args, **kwargs)

    monkeypatch.setattr(Path, "read_text", read)
    commands: list[tuple[list[str], list[str]]] = []

    def render(
        args: list[str], *, input: str = "", **_kwargs: object
    ) -> subprocess.CompletedProcess[str]:
        names = input.splitlines()
        commands.append((args[1:], names))
        entries = (
            (rendered[n] for n in names if n in rendered)
            if names
            else rendered.values()
        )
        return subprocess.CompletedProcess(
            args, 0, "\n".join(map(json.dumps, entries)), ""
        )

    monkeypatch.setattr(render_diff.subprocess, "run", render)
    alpha, beta, gamma, deleted = [
        f"card-text:c/m20/{c}" for c in ("alpha", "beta", "gamma", "deleted")
    ]
    allow = card_text_checks.ALLOWLIST_CHECK

    assert rust.card_text_run([alpha])[0].outcome == "pass"
    assert reads == ["alpha.rs"]
    assert commands == [(["render", "--json", "--written"], ["Alpha"])]
    reads.clear()
    commands.clear()

    narrow = rust.card_text_run([beta, gamma, deleted, allow])
    assert reads == ["beta.rs", "gamma.rs"]
    assert commands == [
        (["render", "--json", "--written"], ["Beta", "Gamma // Delta", "Gone"])
    ]
    assert [r.outcome for r in narrow] == ["fail", "pass", "fail", "fail"]
    assert "Beta differs from its Oracle text" in narrow[0].message
    assert narrow[1].message == (
        "Gamma // Delta now matches its Oracle text: its entry in allowlist.json can go"
    )
    assert "the card store has no card for this file" in narrow[2].message
    assert narrow[3].message == "Gone has an entry but no card file: drop its entry"
    commands.clear()

    monkeypatch.setattr(card_text_checks, "RENDER_ALL_LIMIT", 1)
    assert rust.card_text_run([beta, gamma, deleted, allow]) == narrow
    assert commands == [(["render", "--json"], [])]

    # Later commands on the same renderer reuse its full render, and still fail Beta.
    commands.clear()
    assert rust.card_text_run([beta, gamma, deleted, allow]) == narrow
    assert [r.outcome for r in rust.card_text_run([alpha, gamma])] == ["pass", "pass"]
    assert commands == []

    # A changed face changes the renderer, so it is rendered again.
    binary.write_bytes(b"second build")
    rendered["Beta"]["faces"] = [{"name": "Beta", "text": "Draw a card."}]
    rendered["Gamma // Delta"] = {
        "name": "Gamma",
        "faces": [
            {"name": "Gamma", "text": "Flying."},
            {"name": "Delta", "text": "Vigilance."},
        ],
    }
    outcomes = rust.card_text_run([beta, gamma])
    assert [r.outcome for r in outcomes] == ["pass", "fail"]
    assert "{+vigilance+}" in outcomes[1].message
    assert commands == [(["render", "--json"], [])]

    del rendered["Beta"]
    commands.clear()
    monkeypatch.setattr(card_text_checks, "RENDER_ALL_LIMIT", 100)
    assert rust.card_text_run([beta])[0].message == "Beta did not render"
    assert commands == [(["render", "--json", "--written"], ["Beta"])]


def test_an_allowlist_entry_reruns_only_its_card_and_the_allowlist_check(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    cards = tmp_path / "engine/cards/c/m20"
    cards.mkdir(parents=True)
    lines: list[bytes] = []
    for stem, name in (
        ("alpha", "Alpha"),
        ("beta", "Beta"),
        ("gamma", "Gamma // Delta"),
    ):
        (cards / f"{stem}.rs").write_text("", encoding="utf-8")
        record: card_store.Json = {"name": name, "first_set": "m20"}
        lines.append(card_store.line("card", name, record))
    store = tmp_path / "card-store.tsv"
    card_store.write(store, lines)
    allowlist: Path = tmp_path / "data/card-text-allowlist.json"
    allowlist.parent.mkdir()
    monkeypatch.setattr(paths, "REPO", tmp_path)
    monkeypatch.setattr(card_files, "CARDS", tmp_path / "engine/cards")
    monkeypatch.setattr(card_store, "STORE", store)
    monkeypatch.setattr(card_text, "ALLOWLIST", allowlist)
    family = tomllib.loads(
        (Path(__file__).parents[2] / "ignite/checks/rust.toml").read_text("utf-8")
    )["family"]["card-text"]
    # A digest input is hashed only into the checks that list it or whose digest reads it.
    assert "data/card-text-allowlist.json" in family["digest_inputs"]
    assert "data/card-text-allowlist.json" not in family["inputs"]

    def keys(entries: card_store.Json) -> dict[str, tuple[str | None, list[bytes]]]:
        """What varies in each check's input hash: its digest and its own files."""
        allowlist.write_text(json.dumps(entries), encoding="utf-8")
        return {
            c.check: (c.digest, [(tmp_path / i).read_bytes() for i in c.inputs])
            for c in card_text_checks.list_checks()
        }

    def changed(before: card_store.Json, after: card_store.Json) -> set[str]:
        old, new = keys(before), keys(after)
        return {check for check in old if old[check] != new[check]}

    pin = {"reason": "wording", "note": "n", "diff": []}
    edited = {**pin, "note": "m"}
    alpha, gamma = "card-text:c/m20/alpha", "card-text:c/m20/gamma"
    allow = card_text_checks.ALLOWLIST_CHECK
    both: card_store.Json = {"Alpha": pin, "Gamma // Delta": pin}

    assert changed(both, {**both, "Alpha": edited}) == {alpha, allow}
    assert changed(both, {**both, "Gamma // Delta": edited}) == {gamma, allow}
    assert changed({"Alpha": pin}, both) == {gamma, allow}
    assert changed(both, {"Alpha": pin}) == {gamma, allow}
    # A listing of one crate gives each card the digest the full listing does.
    full = keys(both)
    assert {c.check: c.digest for c in card_text_checks.list_checks(["c"])} == {
        check: digest for check, (digest, _) in full.items() if check != allow
    }


def test_drafts_and_cards_no_oracle_confirmed_need_their_exact_text(
    tmp_path: Path,
) -> None:
    def needs(line: str) -> bool:
        path = tmp_path / "bear.rs"
        path.write_text(f"//! Bear\n{card_header.END}\n{line}static CARD: u8 = 0;\n")
        with patch.object(
            Path, "read_text", autospec=True, side_effect=Path.read_text
        ) as read:
            exact = card_text.needs_exact_text(path)
        read.assert_called_once_with(path, encoding="utf-8")
        return exact

    owes = "// Provisional ({}): `just set debt` says what is left to settle.\n"
    assert not needs("")
    assert not needs(owes.format("proof, oracle-gap, ui"))
    assert needs(owes.format("no-oracle, ui"))
    assert needs(owes.format("unread 3f9c2a41d07b, proof, rulings, ui"))
