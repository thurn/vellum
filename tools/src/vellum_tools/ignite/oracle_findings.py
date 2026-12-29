"""Classify exploration findings after both oracles have reported."""

from __future__ import annotations

import re
from collections.abc import Mapping, Sequence
from typing import cast

from .. import card_facts, oracle_names

MESSAGE_LIMIT = 300

_QUOTED: re.Pattern[str] = re.compile(
    r""""(?:[^"\\]|\\.)*(?:"|$)|(?<!\w)'(?:[^'\\]|\\.)*'(?!\w)"""
)
_NUMBERS: re.Pattern[str] = re.compile(r"\d+")


def clip(text: str) -> str:
    text = " ".join(text.split())
    return text if len(text) <= MESSAGE_LIMIT else text[: MESSAGE_LIMIT - 1] + "…"


def _kind(message: str) -> str:
    """Recognize reports that lack a harness verdict, including older failure messages."""
    if message.startswith(("Forge threw ", "hung:")) or "panicked at" in message:
        return "crash"
    if (
        message.startswith("final state of ")
        or re.match(r'step \d+ \{"assert":.*?\}: Forge has ', message)
        or (
            " expected:<" in message
            and " but was:<" in message
            and not message.startswith("(Targets of ")
        )
    ):
        return "disagreement"
    return "script"


def record(outcome: dict[str, str], scenario: Mapping[str, object]) -> None:
    """Keep the first failure and the underlying comparison through batch reporting."""
    failure = scenario.get("failure") or scenario.get("failures")
    if isinstance(failure, list):
        failure = next(iter(cast(list[object], failure)), None)
    message = str(failure or outcome.get("message", "failed"))
    kind = scenario.get("failure_kind") or _kind(message)
    if outcome["outcome"] == "fail":
        outcome["kind"] = str(kind)
        outcome["message"] = message
    if scenario["status"] == "pass":
        outcome["comparison"] = "agrees with Vellum"
    elif scenario["status"] in ("fail", "allowlisted") and kind == "disagreement":
        outcome["comparison"] = "disagrees too"


def signature(message: str, entry: card_facts.Json, engine: str) -> str:
    """Group messages that differ only in their cards, quoted text or numbers."""
    names = set(card_facts.named_cards([entry]))
    for card in cast(dict[str, card_facts.Json], entry.get("cards", {})).values():
        names.update(
            str(face["name"]) for face in cast(list[card_facts.Json], card["faces"])
        )
    spell = (
        oracle_names.xmage_spelling
        if engine == "xmage"
        else oracle_names.forge_spelling
    )
    renames = oracle_names.renamed(engine)
    names.update(spell(renames.get(name, name)) for name in tuple(names))
    message = _QUOTED.sub("?", message)
    if names:
        pattern = "|".join(
            re.escape(name)
            for name in sorted(names, key=lambda name: (-len(name), name))
        )
        message = re.sub(
            rf"(?<!\w)(?:{pattern})(?!\w)", "?", message, flags=re.IGNORECASE
        )
    return " ".join(_NUMBERS.sub("?", message).split()).casefold()


def finish(
    names: Sequence[str],
    found: Sequence[dict[str, str]],
    entries: Mapping[str, card_facts.Json],
) -> list[dict[str, str]]:
    """Emit one result per reported check, in the order Ignite requested them."""
    by_check = {result["check"]: result for result in found}
    representatives: dict[str, str] = {}
    results: list[dict[str, str]] = []
    for check in dict.fromkeys(names):
        if check not in by_check:
            continue
        row = by_check[check]
        result = {"check": check, "outcome": row["outcome"]}
        results.append(result)
        if "message" not in row:
            continue
        message = row["message"]
        kind = row.get("kind")
        label, _, engine = check.rpartition("/")
        if kind == "script":
            key = signature(message, entries[label], engine)
            first = representatives.setdefault(key, check)
            if first != check:
                result["outcome"] = "pass"
                result["message"] = f"unsupported: same script fault as {first}"
                continue
        if kind == "disagreement":
            other = "forge" if engine == "xmage" else "xmage"
            comparison = by_check.get(f"{label}/{other}", {}).get(
                "comparison", "has no verdict"
            )
            name = "Forge" if other == "forge" else "XMage"
            kind = f"disagreement, {name} {comparison}"
        result["message"] = clip(f"[{kind}] {message}") if kind else message
    return results
