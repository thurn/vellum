"""`just sprint plan`: the depth of a card, and the batch file it writes, which is read here and
never filed."""

from __future__ import annotations

import argparse
import json
import re
import subprocess
from collections import Counter
from pathlib import Path
from typing import Any, cast

import pytest

from vellum_tools import card_store, set_groups
from vellum_tools.sprint import depth, plan

Op = dict[str, Any]


def record(name: str) -> card_store.Json:
    face = {"name": name, "type_line": "Creature", "oracle_text": ""}
    return {
        "name": name,
        "first_set": "abc",
        "layout": "normal",
        "keywords": [],
        "faces": [face],
    }


def made_up(root: Path, held: plan.Filed = plan.Filed()) -> plan.Sources:
    """A pool of 36 provisional cards, a third of each level, and one settled card."""
    names = [f"Card {i:02}" for i in range(36)]
    store = root / "cards.jsonl"
    records = [record(name) for name in [*names, "Settled"]]
    card_store.write(
        store, [card_store.line("card", str(r["name"]), r) for r in records]
    )
    folder = root / "cards" / "cards_1993" / "abc"
    folder.mkdir(parents=True)
    for i, name in enumerate([*names, "Settled"]):
        words = "no-oracle" if i % 3 == 0 else "ui"
        line = "" if name == "Settled" else f"// Provisional ({words}): owed.\n"
        source = (
            f"{line}static CARD: CardDef = Printed::X.abilities(&[Ability::spell()]);\n"
        )
        (folder / f"{set_groups.card_module(name)}.rs").write_text(source)
    days = [
        {
            "day": n,
            "family": "Made up",
            "mechanics": [],
            "themes": ["none"],
            "size": size,
        }
        for n, size in ((1, 12), (2, 9), (3, 9), (4, 9))
    ]
    start = "2027-01-03T22:00:00-08:00"
    (root / "sprint.json").write_text(
        json.dumps(
            {
                "start": start,
                "batch": {"Deep": 2, "Standard": 2, "Plain": 4},
                "prices": {"Deep": 6, "Standard": 5, "Plain": 2.8},
                "days": days,
            }
        )
    )
    (root / "bugs.md").write_text("# Bug history\n")
    allowlist = {name: {} for i, name in enumerate(names) if i % 3 == 1}
    (root / "allow.json").write_text(json.dumps(allowlist))
    (root / "checked.txt").write_text("Ability::spell\n")
    return plan.Sources(
        checked=root / "checked.txt",
        cards=root / "cards",
        store=store,
        bugs=root / "bugs.md",
        allowlist=root / "allow.json",
        sprint=root / "sprint.json",
        filed=lambda: held,
    )


def start_ops(tmp_path: Path, pin: bool = False) -> list[Op]:
    tmp_path.mkdir(exist_ok=True)
    return plan.operations(None, True, pin, made_up(tmp_path))[0]


def labels(op: Op) -> list[str]:
    return cast(list[str], op["fields"].get("labels", []))


def of_kind(ops: list[Op], kind: str) -> list[Op]:
    return [op for op in ops if f"sprint:{kind}" in labels(op)]


def cards_of(ops: list[Op]) -> list[str]:
    return [
        card
        for op in ops
        if op["fields"].get("type") == "epic"
        for card in plan.listed_cards(op["fields"].get("design", ""))
    ]


@pytest.mark.parametrize(
    ("words", "mechanics", "vocabulary", "asking", "differs", "expected"),
    [
        (("no-oracle",), [], {"A::old"}, False, False, depth.DEEP),
        ((), ["rare"], {"A::old"}, False, False, depth.DEEP),
        ((), ["common"], {"A::alone"}, False, False, depth.DEEP),
        ((), [], {"A::buggy"}, False, False, depth.DEEP),
        ((), ["common"], {"A::old"}, False, False, depth.PLAIN),
        (("oracle-gap",), [], {"A::old"}, False, False, depth.STANDARD),
        ((), [], {"A::old"}, True, False, depth.STANDARD),
        ((), [], {"A::old"}, False, True, depth.STANDARD),
        ((), [], {"A::old", "A::unproven"}, False, False, depth.STANDARD),
    ],
)
def test_the_depth_of_a_card_follows_its_risk(
    words: tuple[str, ...],
    mechanics: list[str],
    vocabulary: set[str],
    asking: bool,
    differs: bool,
    expected: str,
) -> None:
    facts = depth.Facts(
        carriers={"rare": 9, "common": 10},
        files={"A::old": 5, "A::alone": 1, "A::buggy": 5, "A::unproven": 2},
        checked=frozenset({"A::old", "A::alone", "A::buggy"}),
        suspect=frozenset({"A::buggy"}),
        differs=frozenset({"Card"} if differs else ()),
    )
    found = depth.level("Card", words, mechanics, frozenset(vocabulary), asking, facts)
    assert found == expected


@pytest.mark.parametrize(
    ("definition", "asking"),
    [
        ("&[when_enters(&draw(you(), 1))]", True),
        ("&[Ability::triggered(Trigger::DIES)]", True),
        ("&[Ability::spell().effect(&may(draw(you(), 1)))]", True),
        ("&[Ability::tap_for_mana(ManaSet::any_color(1))]", True),
        ("&[Ability::replacing(Replacement::ENTERS_TAPPED)]", True),
        ("&[Ability::spell().effect(&scry(you(), 1))]", True),
        ("&[Ability::spell().effect(&damage(Amount::X))]", True),
        ("&[Ability::spell().effect(&draw(you(), 2))] // may", False),
        ('&[]\n#[cfg(feature = "scenarios")]\nME.chooses(1)', False),
    ],
)
def test_a_trigger_or_a_choice_is_read_from_the_definition(
    definition: str, asking: bool
) -> None:
    assert depth.asks(definition) == asking


def test_vocabulary_is_read_from_the_definition_and_the_bug_history() -> None:
    source = '// Old::comment\nPrinted::Me.a(&[Ability::spell(), "In::text"])'
    assert depth.entries(source) == {"Ability::spell"}
    bug = "- **A.** `Filter::Token` and `Filter::Token` again, `Filter::Whose`.\n"
    once = "- **B.** `Effect::asks`, and `x = Effect::asks()`.\n"
    files = {"Filter::Token": 300, "Filter::Whose": 301}
    history = f"# H\n\n{bug * 3}{once * 2}"
    assert depth.suspects(history, files) == {"Filter::Token"}


def levels(sources: plan.Sources) -> dict[str, str]:
    pool = sources.pool()
    return {name: pool.level(name) for name in pool.records}


def test_a_card_that_loses_its_line_changes_no_other_card(tmp_path: Path) -> None:
    sources = made_up(tmp_path)
    depth.write_checked(tmp_path / "written.txt", sources.cards, sources.store)
    listed = (tmp_path / "written.txt").read_text()
    assert listed == "Ability::spell\n"
    before = levels(sources)
    path = sources.cards / "cards_1993" / "abc" / "card_02.rs"
    path.write_text(path.read_text().split("\n", 1)[1])
    after = levels(sources)
    assert sources.checked.read_text() == listed
    assert {n: l for n, l in after.items() if n != "Card 02"} == {
        n: l for n, l in before.items() if n != "Card 02"
    }


def test_a_move_sets_the_level_of_its_card_alone(tmp_path: Path) -> None:
    sources = made_up(tmp_path)
    before = levels(sources)
    settings = json.loads(sources.sprint.read_text())
    settings["moves"] = [
        {"card": "Card 02", "to": depth.STANDARD},
        {"card": "Card 02", "to": depth.DEEP},
    ]
    sources.sprint.write_text(json.dumps(settings))
    assert before["Card 02"] == depth.PLAIN
    assert levels(sources) == {**before, "Card 02": depth.DEEP}


def test_nothing_of_the_first_night_is_handed_out_before_the_sprint_starts(
    tmp_path: Path,
) -> None:
    ready = [
        op
        for op in start_ops(tmp_path)
        if op["fields"].get("type") == "task"
        and op["fields"].get("allocation") != 0
        and not op.get("deps")
    ]
    waits = sorted(str(op["fields"].get("defer_until")) for op in ready)
    # The card batches and the design at 10:00 PM, and the steward's Monday run.
    assert waits == ["2027-01-04T06:00:00Z"] * (len(ready) - 1) + [
        "2027-01-04T14:00:00Z"
    ]
    assert len(ready) > 2


def test_each_kind_has_its_labels_estimate_and_dependencies(tmp_path: Path) -> None:
    ops = start_ops(tmp_path)
    for kind, (extra, estimate) in plan.KINDS.items():
        for op in of_kind(ops, kind):
            assert set(extra) <= set(labels(op)), kind
            assert sum(label.startswith("tier:") for label in labels(op)) == 1
            assert op["fields"]["estimate_minutes"] == estimate
        assert of_kind(ops, kind), kind
    assert "operator-tier" in labels(of_kind(ops, "design")[0])
    assert all("deps" not in op for op in of_kind(ops, "design"))
    assert all("deps" not in op for op in of_kind(ops, "vocabulary"))
    day_two = {f"${i}" for i, op in enumerate(ops) if "day 2" in op["fields"]["title"]}
    cards = [op for op in of_kind(ops, "cards") if op["parent"] in day_two]
    vocabulary = [op for op in of_kind(ops, "vocabulary") if op["parent"] in day_two]
    assert cards and all(
        ops[int(dep["on"][1:])] is vocabulary[0] for op in cards for dep in op["deps"]
    )
    close = [op for op in of_kind(ops, "close") if op["parent"] in day_two][0]
    assert len(close["deps"]) == len(cards) + 2
    epic = ops[0]["fields"]
    assert set(plan.ROUTING) == set(epic["labels"])
    for key, _ in plan.SHARED:
        assert f"## {key}. " in epic["design"]
    steward = [op for op in of_kind(ops, "steward") if "parent" not in op]
    assert steward[0]["fields"]["every_hours"] == 24
    assert set(plan.ROUTING) <= set(labels(steward[0]))


def test_the_first_night_opens_three_batches_and_the_design_of_day_3(
    tmp_path: Path,
) -> None:
    ops = start_ops(tmp_path)

    def is_open(op: Op) -> bool:
        return "deps" not in op and op["fields"].get("allocation") != 0

    opened = [op for op in of_kind(ops, "cards") if is_open(op)]
    assert sorted(op["fields"]["title"].split("(")[1] for op in opened) == [
        "Deep)",
        "Plain)",
        "Standard)",
    ]
    assert all(op["fields"]["title"].startswith("Day 1:") for op in opened)
    parked = [op for op in of_kind(ops, "cards") if op["fields"].get("allocation") == 0]
    assert len(parked) == 2
    designs = [op["fields"]["title"] for op in of_kind(ops, "design") if is_open(op)]
    assert designs == ["Day 3: design Made up"]
    assert not [op for op in of_kind(ops, "vocabulary") if is_open(op)]


def test_no_card_is_in_two_batches(tmp_path: Path) -> None:
    ops = start_ops(tmp_path)
    first = cards_of(ops)
    assert len(first) == 30 and len(set(first)) == 30
    # A later day is filed while days 1 to 3 are open: their cards stay with them.
    held = plan.Filed("EPIC", frozenset({1, 2, 3}), frozenset(first))
    (tmp_path / "later").mkdir()
    later, _ = plan.operations(4, False, False, made_up(tmp_path / "later", held))
    assert later[0]["parent"] == "EPIC"
    assert len(cards_of(later)) == 6 and not set(cards_of(later)) & set(first)
    (tmp_path / "again").mkdir()
    with pytest.raises(ValueError, match="has an epic already"):
        plan.operations(3, False, False, made_up(tmp_path / "again", held))


def test_what_ignite_holds_is_read_from_the_day_epics() -> None:
    design: str = (
        "## principles. P\n- a rule\n\n## cards-1. Batch\n\n- Borrowing, 100 Arrows"
    )
    tickets: list[dict[str, str]] = [
        {"id": "E.1", "title": "Proven Sprint, day 1: A", "status": "closed"},
        {"id": "E.2", "title": "Proven Sprint, day 2: B", "status": "open"},
    ]
    epic: dict[str, str] = {"id": "E", "type": "epic", "title": plan.EPIC}

    def run(*args: str) -> Any:
        if args[0] == "show":
            if args[1] == "E.1":
                return {"design": "## cards-1. Batch\n- Opt"}
            return {"design": design}
        return [epic] if "--label" in args else tickets

    assert plan.filed(run) == plan.Filed(
        "E",
        frozenset({1, 2}),
        frozenset({"Borrowing, 100 Arrows"}),
        {1: ("Opt",), 2: ("Borrowing, 100 Arrows",)},
    )


def test_pinned_accounts_take_the_tickets_two_to_one(tmp_path: Path) -> None:
    ops = start_ops(tmp_path, pin=True)
    accounts = Counter(
        label for op in ops for label in labels(op) if label.startswith("provider:")
    )
    tickets = [op for op in ops if op["fields"].get("type") != "epic"]
    assert sum(accounts.values()) == len(tickets)
    assert abs(accounts["provider:claude-b"] - 2 * accounts["provider:claude-c"]) <= 2


def help_text(*command: str) -> str:
    return subprocess.run(
        ["ignite", "ticket", *command, "--help"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout


def test_the_batch_file_of_a_day_names_only_fields_that_ignite_reads(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    held = plan.Filed("EPIC", frozenset({1, 2}))
    out = tmp_path / "day.json"
    args = argparse.Namespace(day=3, batch=out, start=False, pin_accounts=False)
    assert plan.run(args, made_up(tmp_path, held)) == 0, capsys.readouterr().err
    ops = json.loads(out.read_text())["ops"]
    create = help_text("create")
    # The fields whose flag on `ticket create` is not their own name.
    flags = {
        "title": "<TITLE>",
        "body": "--body-file",
        "design": "--design-file",
        "every_hours": "--every",
        "status": "--release",
    }
    for op in [*ops, *start_ops(tmp_path / "start")]:
        assert set(op) <= {"op", "fields", "parent", "deps"} and op["op"] == "create"
        for name in op["fields"]:
            if name == "defer_until":
                assert help_text("defer")
                continue
            flag = flags.get(name, "--" + name.replace("_", "-"))
            assert re.search(rf"{re.escape(flag)}(?![\w-])", create), name
    for index, op in enumerate(ops):
        refs = [dep["on"] for dep in op.get("deps", [])] + [op.get("parent", "")]
        assert all(int(ref[1:]) < index for ref in refs if ref.startswith("$"))
