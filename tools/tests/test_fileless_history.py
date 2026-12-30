"""The count of cards that need no file, over the commits of a small repository."""

import os
import subprocess
import time
from pathlib import Path

from vellum_tools import card_store, fileless_history

DAY = 86_400


def keywords(*names: str) -> str:
    lines = "".join(f"        {name} = {i},\n" for i, name in enumerate(names))
    return f"bitset! {{\n    Keywords(u64) {{\n{lines}    }}\n}}\n"


def bear(name: str, text: str) -> bytes:
    face = {
        "name": name,
        "type_line": "Creature — Bear",
        "mana_cost": "{G}",
        "oracle_text": text,
    }
    record: card_store.Json = {
        "name": name,
        "first_set": "lea",
        "layout": "normal",
        "faces": [{**face, "power": "2", "toughness": "2"}],
    }
    return card_store.line("card", name, record)


def test_a_new_keyword_adds_its_creatures_from_the_commit_that_landed_it(
    tmp_path: Path,
) -> None:
    now: int = int(time.time())

    def commit(days_ago: int, files: dict[str, bytes]) -> None:
        for name, data in files.items():
            (tmp_path / name).parent.mkdir(parents=True, exist_ok=True)
            (tmp_path / name).write_bytes(data)
        date = f"{now - days_ago * DAY} +0000"
        for args in (["add", "-A"], ["commit", "-qm", "land"]):
            subprocess.run(
                ["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *args],
                cwd=tmp_path,
                check=True,
                env={**os.environ, "GIT_COMMITTER_DATE": date},
            )

    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    old, new = fileless_history.KEYWORDS[-1], fileless_history.KEYWORDS[0]
    commit(60, {old: keywords("FLYING").encode()})
    store = [
        bear("Plain Bear", ""),
        bear("Flying Bear", "Flying"),
        bear("Fearsome Bear", "Fear"),
        bear("Drawing Bear", "Draw a card."),
        bear("Written Bear", ""),
    ]
    card_store.write(tmp_path / "store", store)
    commit(
        40,
        {
            fileless_history.STORE: (tmp_path / "store").read_bytes(),
            "engine/cards/cards_1993/lea/written_bear.rs": b"card",
        },
    )
    # The source moves, which changes no number, and then gains a keyword.
    (tmp_path / old).unlink()
    commit(20, {new: keywords("FLYING").encode()})
    commit(10, {new: keywords("FLYING", "FEAR").encode()})

    found = fileless_history.history(tmp_path, "HEAD")
    assert [entry["count"] for entry in found] == [2, 3]
    landed = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(now - 10 * DAY))
    assert found[1]["at"] == landed
