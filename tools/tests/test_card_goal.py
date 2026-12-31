"""The number of cards in the goal, from a few Scryfall records and a small repository."""

import subprocess
from pathlib import Path

from vellum_tools import card_goal, card_store, fileless_history, scryfall


def card(
    name: str, type_line: str, commander: str = "not_legal", vintage: str = "not_legal"
) -> scryfall.Json:
    return {
        "name": name,
        "oracle_id": name,
        "type_line": type_line,
        "legalities": {"commander": commander, "vintage": vintage, "modern": "legal"},
    }


def stored(name: str, type_line: str) -> bytes:
    face = {"name": name, "type_line": type_line, "oracle_text": "Draw a card."}
    record: card_store.Json = {
        "name": name,
        "oracle_id": name,
        "first_set": "cns",
        "layout": "normal",
        "faces": [face],
    }
    return card_store.line("card", name, record)


def test_the_goal_leaves_out_what_vellum_does_not_mean_to_implement(
    tmp_path: Path,
) -> None:
    reversible: scryfall.Json = {
        "name": "Two Faces",
        "card_faces": [{"oracle_id": "Two Faces", "type_line": "Artifact"}],
        "legalities": {"commander": "legal", "vintage": "legal"},
    }
    bulk = [
        card("Legal", "Instant", "legal", "legal"),
        card("Restricted", "Sorcery", "banned", "restricted"),
        card("Ante", "Sorcery", "banned", "banned"),
        card("Commander Only", "Instant", "legal"),
        reversible,
        card("Plot", "Conspiracy", "banned", "banned"),
        card("Sheet", "Stickers", "legal", "legal"),
        card("Acorn", "Instant"),
        card("Digital Stand-in", "Creature", "legal", "banned"),
    ]
    files = {
        card_goal.EXCLUSIONS: b'{"Digital Stand-in": "not a real card"}',
        fileless_history.KEYWORDS[0]: b"bitset! {\n    Keywords(u64) {\n    }\n}\n",
        "engine/cards/cards_2014/cns/legal.rs": b"card",
        "engine/cards/cards_2014/cns/plot.rs": b"card",
    }
    store = [stored("Legal", "Instant"), stored("Plot", "Conspiracy")]
    store.append(stored("Unwritten Plot", "Conspiracy"))
    (tmp_path / "data").mkdir()
    card_store.write(tmp_path / fileless_history.STORE, store)
    for name, data in files.items():
        (tmp_path / name).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / name).write_bytes(data)
    identity = ("-c", "user.name=t", "-c", "user.email=t@example.com")
    for args in (["init", "-q"], ["add", "-A"], ["commit", "-qm", "land"]):
        subprocess.run(["git", *identity, *args], cwd=tmp_path, check=True)

    # `Plot` is implemented but outside the goal, and `Unwritten Plot` is not implemented.
    assert card_goal.count(bulk, tmp_path, "HEAD") == {"count": 5, "outside": 1}
