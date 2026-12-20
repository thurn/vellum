"""Step 8 of the landing rule: random games that include the card raise no invariant.

The Rust test `batch::named_cards_keep_the_invariants`
(`engine/crates/vellum_search/tests/all/batch.rs`) plays the games and writes a JSON line for
each. It runs as `just fuzz` runs the fuzz tests: an optimized build that keeps the debug
assertions and overflow checks, which check the invariants at every step.

1. The pools: three games for every card, in decks of 23 of the batch's cards.
2. The singles: 20 games of each card that was in a failing pool game, in a deck of that card
   and basic lands. A card whose singles fail is rejected as `fuzz`.
3. A failing pool game none of whose cards failed its singles rejects every card of both decks
   as `fuzz-interaction`: the fault is in how two cards meet, which is an engine fault and not
   one card's, and the cards come back in the next round.
4. The notes say how many games were played and failed, and which cards were most often in a
   game that outgrew the engine's `Small` layout, with the lists that filled. No card is
   rejected for that.

A bucket is `fuzz:` and the failure's first line with its seed and numbers taken out, so that
games failing the same way share a bucket.
"""

from __future__ import annotations

import json
import os
import re
import tempfile
from collections import Counter
from collections.abc import Mapping
from pathlib import Path
from typing import TYPE_CHECKING, cast

from ... import card_check, card_store, paths
from ..report import InfrastructureError

if TYPE_CHECKING:
    from ..driver import Card
    from ..report import Report

Json = card_store.Json

COMMAND = [
    "cargo",
    "test",
    "--release",
    "-p",
    "vellum_search",
    "--test",
    "all",
    "--",
    "batch::",
    "--include-ignored",
    "--nocapture",
]

# As the `fuzz` recipe in the justfile: an optimized build that keeps the invariant checks.
CHECKED = {
    "CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS": "true",
    "CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS": "true",
}

# How many of the cards most often in a game that outgrew `Small` the notes list.
WIDENED_SHOWN = 20

# The longest bucket name, past which a failure's text is cut.
BUCKET_LENGTH = 120

# Conservative cap on concurrent fuzz games inside one test process.
MAX_WORKERS = 4


def worker_grant(env: Mapping[str, str] | None = None) -> int:
    """The worker count to pass to `batch::` from `IGNITE_CORES`.

    Falls back to 1 when no valid grant is set so standalone runs never
    oversubscribe the host, and caps the grant at `MAX_WORKERS`.
    """
    raw = (os.environ if env is None else env).get("IGNITE_CORES", "").strip()
    if not raw.isdigit():
        return 1
    cores = int(raw)
    return min(cores, MAX_WORKERS) if cores >= 1 else 1


def said(failure: str) -> str:
    """`failure` without the test name and seed that the test's checks put first."""
    return re.sub(r"^.*?seed \d+: ", "", failure)


def bucket(failure: str) -> str:
    """The bucket of a game that failed with `failure`: what it said, with every number as
    `N`."""
    text = re.sub(r"\d+", "N", said(failure)).strip()
    return f"fuzz:{text[:BUCKET_LENGTH]}"


def play(names: list[str], singles: bool) -> list[Json] | str:
    """The games' lines for a batch of `names`, the pools or the singles, or what went wrong
    when the test wrote no report."""
    root = paths.cache_root() / "phase"
    root.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=root, prefix="fuzz-") as scratch:
        listed = Path(scratch) / "cards.txt"
        listed.write_text("".join(f"{name}\n" for name in names))
        report = Path(scratch) / "games.jsonl"
        env = {
            **CHECKED,
            "VELLUM_FUZZ_CARDS": str(listed),
            "VELLUM_FUZZ_REPORT": str(report),
            "VELLUM_FUZZ_JOBS": str(worker_grant()),
        }
        if singles:
            env["VELLUM_FUZZ_SINGLES"] = "1"
        result = card_check.command(COMMAND, env=env)
        if result.returncode != 0 or not report.is_file():
            return card_check.first_error(result.stdout + result.stderr)
        try:
            return [
                cast(Json, json.loads(line))
                for line in report.read_text().splitlines()
                if line.strip()
            ]
        except ValueError as error:
            return f"malformed fuzz report: {error}"


def deck_names(line: Json) -> list[str]:
    decks = cast(list[list[str]], line["decks"])
    return [name for deck in decks for name in deck]


def widened(games: list[Json]) -> list[dict[str, object]]:
    """The cards most often in a game that outgrew `Small`, with the lists that filled."""
    count: Counter[str] = Counter()
    lists: dict[str, Counter[str]] = {}
    for game in games:
        filled = cast(list[str], game["widened"])
        if not filled:
            continue
        for name in set(deck_names(game)):
            count[name] += 1
            lists.setdefault(name, Counter()).update(filled)
    shown: list[dict[str, object]] = []
    for name, n in count.most_common(WIDENED_SHOWN):
        shown.append({"card": name, "games": n, "lists": dict(lists[name])})
    return shown


class Fuzz:
    name = "fuzz"

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        if not cards:
            return []
        by_name = {card.name: card for card in cards}
        pools = play(list(by_name), singles=False)
        if isinstance(pools, str):
            raise InfrastructureError(self.name, "fuzz:no-report", pools)
        if not pools:
            raise InfrastructureError(
                self.name, "fuzz:no-report", "fuzz pool run wrote no games"
            )
        covered_pools = {name for game in pools for name in deck_names(game)}
        missing_pools = sorted(set(by_name) - covered_pools)
        if missing_pools:
            raise InfrastructureError(
                self.name,
                "fuzz:incomplete",
                f"fuzz pool report omitted {len(missing_pools)} card(s), first {missing_pools[0]}",
            )
        failing = [game for game in pools if not game["ok"]]
        suspects = sorted(
            {name for game in failing for name in deck_names(game) if name in by_name}
        )
        singles = play(suspects, singles=True) if suspects else []
        rejected: set[str] = set()
        if isinstance(singles, str):
            raise InfrastructureError(self.name, "fuzz:no-report", singles)
        if suspects:
            covered_singles = {str(game.get("card")) for game in singles}
            missing_singles = sorted(set(suspects) - covered_singles)
            if missing_singles:
                raise InfrastructureError(
                    self.name,
                    "fuzz:incomplete",
                    f"fuzz singles report omitted {len(missing_singles)} card(s), first {missing_singles[0]}",
                )
        for game in singles:
            name = str(game.get("card"))
            if game["ok"] or name in rejected or name not in by_name:
                continue
            failure = str(game["failure"])
            detail = f"seed {game['seed']}: {said(failure)}"
            report.reject(by_name[name], "fuzz", detail, bucket(failure))
            rejected.add(name)
        alone = set(rejected)
        for game in failing:
            names = [name for name in deck_names(game) if name in by_name]
            if any(name in alone for name in names):
                continue
            failure = str(game["failure"])
            decks = json.dumps(game["decks"])
            detail = f"seed {game['seed']}, decks {decks}: {said(failure)}"
            for name in names:
                if name not in rejected:
                    report.reject(
                        by_name[name], "fuzz-interaction", detail, bucket(failure)
                    )
                    rejected.add(name)
        played = pools + singles
        report.note(
            "fuzz",
            {
                "games": len(played),
                "failures": sum(not game["ok"] for game in played),
                "widened": widened(played),
            },
        )
        print(
            f"{self.name}: {len(played)} games, {len(rejected)} cards rejected",
            flush=True,
        )
        return [card for card in cards if card.name not in rejected]


STEP = Fuzz()
