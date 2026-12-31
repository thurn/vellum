"""`card diverge`: record that Vellum and one oracle, XMage or Forge, disagree about a scenario.

A card that is right can still fail in an oracle, and an entry in one of two files lets that
failure pass:

- data/oracle-divergences.json holds only unambiguous rules bugs of the oracle: its own engine or
  card definition makes a game between people go differently from what the Comprehensive Rules or
  a ruling say. Each entry names the `code` at fault, so a reader can check the claim. Our
  harness, an AI that chooses or pays, and XMage's test player are never such code.
- data/oracle-unconfirmed.json holds the other disagreements where the other oracle agrees with
  Vellum, each with a `kind`: `harmless` (the game ends up the same, as when the oracle only
  lists as playable something that can't be paid for or completed) or `unproven` (nobody has found the code at fault, or
  the rules leave room for the oracle's reading).

A failure that our script, the harness or an AI causes, or an extra question whose answer changes
nothing, is in neither: it is a gap in data/oracle-exporter-gaps.json.

An entry is also the easiest way to hide a wrong definition, so a card writer never edits the
files. `card diverge <card> <scenario> <xmage|forge> --cr <rule> --reason <text>` with `--code
<path>#<member>` or `--unconfirmed <kind>` plays the card's scenarios in both oracles and writes
the entry only when:

- the named oracle fails that scenario;
- the other oracle plays it and passes, so two engines of three (Vellum, the other oracle) agree
  and the named one is the odd one out;
- the rule exists in the release pinned in data/rules-version.json, whose text the tool quotes
  itself;
- the file that `--code` names exists in the oracle's pinned source.

Otherwise it refuses and says why. When both oracles fail the scenario, or the other cannot play
it, the definition is treated as wrong. The one exception is a rules bug (`--code`) when the other
oracle is XMage and XMage does not implement the card at all, as with a mechanic whose cards
all sit on its sets' `unfinished` lists: no run of it can ever back the entry, so the code at
fault and the rule stand alone. Once XMage implements the card, its result counts again.
`--code` for a scenario that is unconfirmed moves its
entry to the rules bugs.

An entry names a generated scenario by its number, but matches it by its label alone
(`oracle_lists.unnumbered`), since a change to derivation renumbers the scenarios. Scenarios of
one card with the same label share an entry, which is stale only when none of them fails.

Two checks keep the files honest after that. `divergences` (a source check) fails an entry that
is malformed, names no single card, scenario and oracle, names code that can't be a rules bug, is
in both files, or whose `cr` does not quote the rule it names. The oracle run fails (`faults`)
when an entry's scenario now passes in its own oracle, so that a fixed XMage or Forge loses its
entries, or when the other oracle does not pass it, unless it is a rules bug of a card XMage
does not implement.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections.abc import Callable, Mapping
from pathlib import Path
from typing import cast

from . import (
    card,
    card_check,
    card_store,
    citations,
    oracle_lists,
    oracle_summary,
    paths,
    xmage_classes,
)

Json = card_store.Json

ORACLES = ("xmage", "forge")
DIVERGENCES: Path = paths.REPO / "data" / "oracle-divergences.json"
UNCONFIRMED: Path = paths.REPO / "data" / "oracle-unconfirmed.json"
FIELDS = {"oracle", "card", "scenario", "cr", "reason"}
KINDS = ("harmless", "unproven")
# Where each oracle keeps its own rules and card definitions. Forge's AI (`forge-ai`) and XMage's
# test player (`Mage.Tests`) are outside: they choose and pay for the script, as a person would.
RULES_CODE: dict[str, tuple[str, ...]] = {
    "xmage": ("Mage/src/main/java/mage/", "Mage.Sets/src/mage/"),
    "forge": (
        "forge-game/src/main/java/",
        "forge-core/src/main/java/",
        "forge-gui/res/",
    ),
}
# The `cr` field: `CR 701.23b (link): "quotation"`.
CR_FIELD: re.Pattern[str] = re.compile(
    r"^CR (?P<number>\d{1,3}(?:\.\d+[a-z]*)?) "
    r'\(https://yawgatog\.com/resources/magic-rules/#(?P<anchor>\w+)\): "(?P<quote>.+)"$'
)


class Refused(Exception):
    """The tool will not write the entry; the message says why."""


def other(oracle: str) -> str:
    return ORACLES[1 - ORACLES.index(oracle)]


def unimplemented(oracle: str, card_name: str) -> bool:
    """Whether `oracle`'s own source shows that it does not implement the card, so that it can
    never play it. Only XMage is asked: its set files say which cards it implements."""
    if oracle != "xmage" or card_name == "Generated":
        return False
    names = xmage_classes.xmage_cards(xmage_classes.checkout())
    # No names at all is a missing checkout, which shows nothing about this card.
    return bool(names) and names.isdisjoint({card_name, card_name.split(" // ")[0]})


def statuses(report: Mapping[str, object], oracle: str) -> dict[str, str]:
    """Each scenario of `oracle`'s result in an oracle report, "card / scenario" to its
    status."""
    result = cast(Json, report.get(oracle, {}))
    return {
        f"{s['card']} / {s['name']}": str(s["status"])
        for s in cast(list[Json], result.get("scenarios", []))
    }


def rule_quotation(number: str, rules: Mapping[str, str]) -> str | None:
    """The `cr` field for rule `number`: the rule's own text, without its examples, linked to
    the rules page; None when the pinned release has no such rule."""
    anchor = citations.anchor_of(number)
    if anchor not in rules:
        return None
    text = rules[anchor].split(" Example: ")[0].strip()
    link = f"https://yawgatog.com/resources/magic-rules/#{anchor}"
    return f'CR {number} ({link}): "{text}"'


def code_problem(oracle: str, code: str) -> str | None:
    """Why `code` can't be what is at fault in a rules bug of `oracle`, or None."""
    path, _, member = code.partition("#")
    if not path or not member:
        return "`code` must read <path>#<member>, e.g. forge-gui/res/cardsfolder/f/fork.txt#A"
    if ".." in path.split("/") or not path.startswith(RULES_CODE[oracle]):
        return (
            f"{path} is not {oracle}'s rules or card code ({', '.join(RULES_CODE[oracle])}):"
            " a fault in an AI, a test player or our harness is a gap in"
            " data/oracle-exporter-gaps.json"
        )
    return None


def judge(
    report: Mapping[str, object],
    card_name: str,
    scenario: str,
    oracle: str,
    number: str,
    reason: str,
    rules: Mapping[str, str],
    evidence: Mapping[str, str],
    unconfirmed: bool = False,
    lacks: Callable[[str, str], bool] = unimplemented,
) -> dict[str, str]:
    """The entry for `oracle` failing `scenario` of `card_name`, or `Refused` saying why not,
    from an oracle report (`oracle.json`) of the card's scenarios. `evidence` is the entry's
    `code` or its `kind`. `unconfirmed` says that the scenario is listed as unconfirmed, so
    that its allowed failure may become a rules bug."""
    if oracle not in ORACLES:
        raise Refused(f"the oracle is xmage or forge, not {oracle!r}")
    if not reason.strip():
        raise Refused("--reason must say what that oracle does")
    key = f"{card_name} / {scenario}"
    if key not in statuses(report, oracle):
        # A report names a double-faced card by its front face.
        front = card_name.split(" // ")[0]
        if f"{front} / {scenario}" in statuses(report, oracle):
            card_name, key = front, f"{front} / {scenario}"
    named = statuses(report, oracle).get(key)
    if named is None:
        raise Refused(f"{oracle} did not play {key!r}")
    if named == "allowlisted" and unconfirmed and "code" in evidence:
        named = "fail"
    if named == "allowlisted":
        raise Refused(f"{oracle} already has an entry for {key!r}")
    if named != "fail":
        raise Refused(
            f"{oracle} does not fail {key!r} (it is {named}), so there is nothing to record"
        )
    agreeing = other(oracle)
    seen = statuses(report, agreeing).get(key)
    if seen == "fail":
        raise Refused(
            f"{agreeing} fails {key!r} too, so both oracles disagree with Vellum:"
            " the definition is wrong"
        )
    alone = seen == "unsupported" and "code" in evidence and lacks(agreeing, card_name)
    if seen != "pass" and not alone:
        raise Refused(
            f"{agreeing} did not play {key!r} (it is {seen or 'missing'}), so nothing shows"
            f" that {oracle} is the one that is wrong"
        )
    cr = rule_quotation(number.removeprefix("CR ").strip(), rules)
    if cr is None:
        raise Refused(f"CR {number} is not a rule in the pinned release")
    return {
        "oracle": oracle,
        "card": card_name,
        "scenario": scenario,
        "cr": cr,
        **evidence,
        "reason": reason.strip(),
    }


def problems(
    entries: object, rules: Mapping[str, str], evidence: str = "code"
) -> list[str]:
    """What is wrong with the entries of the rules bugs, or with `evidence` of `kind` those of
    the unconfirmed disagreements, one line each."""
    fields_needed = FIELDS | {evidence}
    if not isinstance(entries, list):
        return ["the file is not a list of entries"]
    found: list[str] = []
    seen: set[tuple[str, str, str]] = set()
    for index, entry in enumerate(entries):
        where = f"entry {index + 1}"
        if not isinstance(entry, dict) or set(entry) != fields_needed:
            found.append(
                f"{where}: must have exactly the fields {sorted(fields_needed)}"
            )
            continue
        fields = entry
        if not all(isinstance(v, str) and v.strip() for v in fields.values()):
            found.append(f"{where}: every field must be a non-empty string")
            continue
        text = cast(dict[str, str], fields)
        where = f"{text['card']} / {text['scenario']} ({text['oracle']})"
        if text["oracle"] not in ORACLES:
            found.append(f"{where}: the oracle is xmage or forge")
        elif evidence == "code" and (why := code_problem(text["oracle"], text["code"])):
            found.append(f"{where}: {why}")
        if evidence == "kind" and text["kind"] not in KINDS:
            found.append(f"{where}: the kind is one of {', '.join(KINDS)}")
        if "*" in text["card"] or "*" in text["scenario"]:
            found.append(f"{where}: no wildcard; name one card and one scenario")
        key = (text["oracle"], text["card"], text["scenario"])
        if key in seen:
            found.append(f"{where}: listed twice")
        seen.add(key)
        match = CR_FIELD.match(text["cr"])
        if match is None:
            found.append(f'{where}: `cr` must read CR <rule> (<link>): "<rule text>"')
            continue
        number = match["number"]
        anchor = citations.anchor_of(number)
        if anchor not in rules:
            found.append(f"{where}: CR {number} is not a rule in the pinned release")
        elif anchor != match["anchor"]:
            found.append(f"{where}: the link is not CR {number}'s")
        else:
            # An entry may quote part of the rule, in pieces between ellipses.
            quote = citations.normalize(match["quote"]).replace('"', "'")
            if not all(s in rules[anchor] for s in citations.segments(quote)):
                found.append(f"{where}: the quotation is not CR {number}'s text")
    return found


def all_problems(
    bugs: object, unconfirmed: object, rules: Mapping[str, str]
) -> list[str]:
    """What is wrong with the entries of both files, one line each."""
    found = problems(bugs, rules) + problems(unconfirmed, rules, "kind")
    if found:
        return found
    both = {scenario_key(e) for e in cast(list[dict[str, str]], bugs)} & {
        scenario_key(e) for e in cast(list[dict[str, str]], unconfirmed)
    }
    return [
        f"{card} / {scenario} ({oracle}): in both files"
        for card, scenario, oracle in sorted(both)
    ]


def scenario_key(entry: Mapping[str, str]) -> tuple[str, str, str]:
    """The card, scenario and oracle that `entry` matches, a generated scenario without
    its number."""
    return (
        entry["card"],
        oracle_lists.unnumbered(entry["scenario"]),
        entry["oracle"],
    )


def faults(
    results: Mapping[str, object],
    lacks: Callable[[str, str], bool] = unimplemented,
) -> list[str]:
    """The entries of an oracle run's results (name to result) that should not stand: those
    whose scenario now passes in the oracle they blame, which has been fixed, and those whose
    scenario the other oracle does not pass, unless it is a rules bug of a card the other
    does not implement. Prints each."""
    found: list[str] = []
    for engine in ORACLES:
        if engine not in results:
            continue
        for s in cast(list[Json], cast(Json, results[engine]).get("scenarios", [])):
            key = f"{s['card']} / {s['name']}"
            if s.get("stale_allowlist"):
                found.append(f"{engine} now passes {key!r}: remove its entry")
            elif s["status"] == "allowlisted" and other(engine) in results:
                seen = statuses(results, other(engine)).get(key)
                alone = (
                    seen == "unsupported"
                    and lists(DIVERGENCES, (str(s["card"]), str(s["name"]), engine))
                    and lacks(other(engine), str(s["card"]))
                )
                if seen != "pass" and not alone:
                    found.append(
                        f"{other(engine)} does not pass {key!r}, so {engine}'s entry"
                        " has no backing"
                    )
    for line in found:
        print(f"oracle: divergence: {line}")
    return found


def failed(results: Mapping[str, Json]) -> bool:
    """Whether an oracle run fails: an oracle failed a scenario with no entry, or an entry
    should not stand (`faults`)."""
    return any(r["fail"] for r in results.values()) or bool(faults(results))


def step(*args: str) -> int:
    """The `divergences` step: `--fetch` to fetch the pinned rules when they are not cached."""
    version = citations.pinned(paths.REPO)
    rules, missing = citations.step_rules(version, bool(args) and args[0] == "--fetch")
    if rules is None:
        print(f"divergences: skipped: {missing}")
        return 0
    found = all_problems(
        oracle_lists.entries(DIVERGENCES),
        oracle_lists.entries(UNCONFIRMED),
        rules,
    )
    for line in found:
        print(f"divergences: {line}")
    return 1 if found else 0


def oracle_report(name: str) -> Json | str:
    """The report of every oracle's run of card `name`'s scenarios, or why there is none."""
    result = card_check.command(
        [sys.executable, "-m", "vellum_tools.cli", "oracle", name, "--no-sim"],
        paths.REPO,
    )
    start = result.stdout.find("\n{")
    text = result.stdout[start + 1 :] if start >= 0 else result.stdout
    try:
        summary = (
            cast(Json, json.JSONDecoder().raw_decode(text)[0])
            if text.startswith("{")
            else None
        )
    except json.JSONDecodeError:
        summary = None
    if summary is None:
        return "the oracles did not run: " + card_check.first_error(
            result.stdout + result.stderr
        )
    return cast(Json, json.loads(Path(str(summary["report"])).read_text()))


def write(path: Path, entry: dict[str, str]) -> None:
    oracle_lists.write(path, [*oracle_lists.entries(path), entry])


def remove_stale(
    path: Path, report: Mapping[str, object], name: str, scenario: str, oracle: str
) -> None:
    """Remove the entries matching a scenario only after the named oracle passes it, and
    fails no other scenario that they match."""
    key = f"{name} / {scenario}"
    seen = statuses(report, oracle)
    if seen.get(key) != "pass":
        raise Refused(f"{oracle} has not passed {key!r}")
    matched = oracle_summary.match_key(name, scenario)
    for played, status in seen.items():
        card_name, _, other_scenario = played.partition(" / ")
        if (
            status in ("fail", "allowlisted")
            and oracle_summary.match_key(card_name, other_scenario) == matched
        ):
            raise Refused(f"{oracle} still fails {played!r}, which shares the entry")
    if not take(path, (name, scenario, oracle)):
        raise Refused(f"no divergence for {key!r}")


def lists(path: Path, key: tuple[str, str, str]) -> bool:
    """Whether the file at `path` has an entry that matches `key`, the card, scenario and
    oracle."""
    card_name, scenario, oracle = key
    wanted = card_name, oracle_lists.unnumbered(scenario), oracle
    return any(scenario_key(e) == wanted for e in oracle_lists.entries(path))


def take(path: Path, key: tuple[str, str, str]) -> bool:
    """Removes every entry that matches `key` from the file at `path`; whether there was
    one."""
    card_name, scenario, oracle = key
    wanted = card_name, oracle_lists.unnumbered(scenario), oracle
    entries = oracle_lists.entries(path)
    kept = [e for e in entries if scenario_key(e) != wanted]
    if len(kept) == len(entries):
        return False
    oracle_lists.write(path, kept)
    return True


def run(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    if args.name == "Generated":
        # Randomly generated scenarios are grouped under this name in the oracle dump.
        name = args.name
    else:
        with card_store.Store(sources.store) as store:
            found = card.find(args.name, store)
        if isinstance(found, str):
            print(f"card: {found}", file=sys.stderr)
            return 1
        name = str(found["name"])
    if args.remove:
        report = oracle_report(name)
        if isinstance(report, str):
            print(f"card diverge: refused: {report}", file=sys.stderr)
            return 1
        try:
            key = (name, args.scenario, args.oracle)
            path = UNCONFIRMED if lists(UNCONFIRMED, key) else DIVERGENCES
            remove_stale(path, report, name, args.scenario, args.oracle)
        except Refused as e:
            print(f"card diverge: refused: {e}", file=sys.stderr)
            return 1
        print(
            f"card diverge: removed {args.oracle}'s stale entry for {args.scenario!r} of {name}"
        )
        return 0
    if not args.cr or not args.reason:
        print(
            "card diverge: --cr and --reason are required when recording a divergence",
            file=sys.stderr,
        )
        return 1
    if bool(args.code) == bool(args.unconfirmed):
        print(
            "card diverge: give --code <path>#<member> for a rules bug whose code you have read,"
            f" or --unconfirmed {'|'.join(KINDS)}. A failure of our script, the harness or an AI,"
            " or a question whose answer changes nothing, is a gap in"
            " data/oracle-exporter-gaps.json instead",
            file=sys.stderr,
        )
        return 1
    if args.code:
        why = code_problem(args.oracle, args.code)
        source = (
            paths.cache_root() / "oracles" / args.oracle / args.code.partition("#")[0]
        )
        if why is None and not source.is_file():
            why = f"{source} does not exist"
        if why is not None:
            print(f"card diverge: refused: {why}", file=sys.stderr)
            return 1
    evidence = {"code": args.code} if args.code else {"kind": args.unconfirmed}
    version = citations.pinned(paths.REPO)
    rules, missing = citations.step_rules(version, True)
    if rules is None:
        print(f"card diverge: refused: {missing}", file=sys.stderr)
        return 1
    report = oracle_report(name)
    if isinstance(report, str):
        print(f"card diverge: refused: {report}", file=sys.stderr)
        return 1
    try:
        front = name.split(" // ")[0]
        listed = any(
            lists(UNCONFIRMED, (n, args.scenario, args.oracle)) for n in {name, front}
        )
        entry = judge(
            report,
            name,
            args.scenario,
            args.oracle,
            args.cr,
            args.reason,
            rules,
            evidence,
            listed,
        )
    except Refused as e:
        print(f"card diverge: refused: {e}", file=sys.stderr)
        return 1
    if args.code:
        take(UNCONFIRMED, scenario_key(entry))
    write(DIVERGENCES if args.code else UNCONFIRMED, entry)
    what = "rules bug" if args.code else "unconfirmed disagreement"
    print(
        f"card diverge: recorded {args.oracle}'s {what} in {args.scenario!r} of {name}"
    )
    return 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "diverge",
        help="record that XMage or Forge disagrees about a scenario, when the other agrees",
    )
    p.add_argument("name", help="the card's name or slug")
    p.add_argument("scenario", help="the scenario's name, as `card check` prints it")
    p.add_argument("oracle", choices=ORACLES, help="the oracle that disagrees")
    p.add_argument("--cr", help="the rule that says so, e.g. 701.23b")
    p.add_argument("--reason", help="what that oracle does instead")
    p.add_argument(
        "--code",
        help="for a rules bug: the oracle's code at fault, <path in its source>#<member>",
    )
    p.add_argument(
        "--unconfirmed",
        choices=KINDS,
        help="for any other disagreement: the game ends up the same,"
        " or its cause or the rule is not certain",
    )
    p.add_argument(
        "--remove", action="store_true", help="remove an entry after that oracle passes"
    )
    p.set_defaults(func=run)
