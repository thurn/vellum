"""How many cards Vellum means to implement, counted from Scryfall.

The goal is every card that Scryfall lists as legal, restricted or banned in Commander or Vintage,
except conspiracies and sticker sheets. A sticker sheet is not a card (CR 123), though Scryfall
lists it as one. A card that `data/card-pool-exclusions.json` names is not in the goal either:
Vellum has decided not to implement it. Acorn and silver-bordered cards are `not_legal` in both formats, and so is a card
from a set that is not out yet, so the number grows as sets are released.

The dashboard's Cards page runs `python -m vellum_tools.card_goal <commit>` once a day. The output
is `{"count": <cards>, "outside": <cards>}`. `outside` is how many cards are implemented at the
commit although the goal leaves them out, such as the dungeons. The page counts every implemented
card, so it needs this number to compare that count with the goal.
"""

from __future__ import annotations

import argparse
import json
import sys
from collections.abc import Iterable
from pathlib import Path
from typing import cast

from . import cards, fileless_history, paths, scryfall, store_cards

FORMATS = ("commander", "vintage")
EXCLUSIONS = "data/card-pool-exclusions.json"
LEFT_OUT = ("Conspiracy", "Stickers")
# The page asks once a day. Slightly less, so that its next run finds the last file too old.
MAX_AGE = 23 * 3600


def in_goal(card: scryfall.Json) -> bool:
    legalities = cast(scryfall.Json, card.get("legalities", {}))
    if all(legalities.get(name, "not_legal") == "not_legal" for name in FORMATS):
        return False
    faces = cast(list[scryfall.Json], card.get("card_faces", [{}]))
    type_line = str(card.get("type_line") or faces[0].get("type_line", ""))
    return not type_line.startswith(LEFT_OUT)


def count(bulk: Iterable[scryfall.Json], repo: Path, tip: str) -> dict[str, int]:
    """The output the module's docstring describes, from the cards of a bulk file."""
    excluded = json.loads(fileless_history.git(repo, "show", f"{tip}:{EXCLUSIONS}"))
    goal = {
        cards.oracle_id(card)
        for card in bulk
        if in_goal(card) and card["name"] not in excluded
    }
    known = fileless_history.keywords_at(repo, tip)
    outside = sum(
        record["oracle_id"] not in goal
        and (written or store_cards.complete(record, known) is not None)
        for record, written in fileless_history.records_at(repo, tip)
    )
    return {"count": len(goal), "outside": outside}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    parser.add_argument("commit", nargs="?", default="HEAD")
    args = parser.parse_args(argv)
    bulk = scryfall.bulk_file("oracle_cards", max_age=MAX_AGE)
    json.dump(count(scryfall.objects(bulk), paths.REPO, args.commit), sys.stdout)
    print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
