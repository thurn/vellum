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
from vellum_tools.sprint import depth, finish, opening, plan

# The sprint's start, the review of the first night and the first morning, as the file has them.
START = "2027-01-04T06:00:00Z"
REVIEW = "2027-01-04T14:00:00Z"
MORNING = "2027-01-04T16:00:00Z"
COMMIT = "0123456789abcdef0123456789abcdef01234567"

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
        commit=lambda: COMMIT,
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


def until(op: Op) -> str:
    return str(op["fields"].get("defer_until", ""))


def titles(ops: list[Op]) -> list[str]:
    return [op["fields"]["title"] for op in ops if op["op"] == "create"]


def test_every_ticket_has_its_start_time_and_none_is_parked(tmp_path: Path) -> None:
    ops = start_ops(tmp_path)
    assert all("allocation" not in op["fields"] for op in ops)
    work = [op for op in ops if op["fields"]["type"] == "task"]
    assert all(until(op) >= START for op in work)
    first_night = [op for op in work if until(op) == START]
    assert [t for t in titles(first_night) if not t.startswith("Day 1: cards ")] == [
        "Day 3: design Made up"
    ]
    assert len(first_night) == len(opening.LEVELS) + 1
    assert all("deps" not in op for op in first_night)
    at = {op["fields"]["title"]: until(op) for op in work}
    assert at["Day 2: one spelling for each idea of Made up"] == MORNING
    assert at["Day 3: one spelling for each idea of Made up"] == "2027-01-05T06:00:00Z"
    third = {when for t, when in at.items() if t.startswith("Day 3: cards ")}
    assert third == {"2027-01-06T06:00:00Z"}
    assert at["Day 2: oracle gaps"] == "2027-01-05T06:00:00Z"
    assert at["Days 1 and 2: design the everyday keywords"] == "2027-01-07T15:00:00Z"
    assert at["Proven Sprint: audit of depth, Jan 9"] == "2027-01-10T06:00:00Z"
    assert at["Proven Sprint: audit of depth, Jan 16"] == "2027-01-17T06:00:00Z"
    assert at["Proven Sprint: the steward's extra run of Monday morning"] == REVIEW
    # The designer files the builds and the review, with the times its ticket prints.
    designs = {op["fields"]["title"]: op["fields"] for op in of_kind(ops, "design")}
    assert sorted(designs) == [
        "Day 3: design Made up",
        "Days 1 and 2: design the everyday keywords",
    ]
    design = designs["Day 3: design Made up"]
    assert "each build: 2027-01-05T06:00:00Z" in design["body"]
    assert "the review: 2027-01-05T06:00:00Z" in design["body"]
    # No vocabulary can be ready for day 1, and days 1 and 2 have no design of their own.
    assert not [t for t in titles(ops) if t.startswith("Day 1: one spelling")]


def test_each_kind_has_its_labels_estimate_and_dependencies(tmp_path: Path) -> None:
    ops = start_ops(tmp_path)
    for kind, (extra, estimate) in plan.KINDS.items():
        for op in of_kind(ops, kind):
            assert set(extra) <= set(labels(op)), kind
            assert sum(label.startswith("tier:") for label in labels(op)) == 1
            assert op["fields"]["estimate_minutes"] == estimate
        assert of_kind(ops, kind), kind
    assert "operator-tier" in labels(of_kind(ops, "design")[0])
    day_two = {f"${i}" for i, op in enumerate(ops) if "day 2" in op["fields"]["title"]}
    cards = [op for op in of_kind(ops, "cards") if op["parent"] in day_two]
    vocabulary = [op for op in of_kind(ops, "vocabulary") if op["parent"] in day_two]
    assert cards and all(
        ops[int(dep["on"][1:])] is vocabulary[0] for op in cards for dep in op["deps"]
    )
    close = [op for op in of_kind(ops, "close") if op["parent"] in day_two][0]
    assert len(close["deps"]) == len(cards) + 1
    shared = titles(ops).index("Proven Sprint: shared work")
    for kind in ("oracle", "coverage", "audit"):
        assert {op["parent"] for op in of_kind(ops, kind)} == {f"${shared}"}
    assert len(of_kind(ops, "oracle")) == len(of_kind(ops, "coverage")) == 3
    epic = ops[0]["fields"]
    assert set(plan.ROUTING) == set(epic["labels"])
    assert f"Starting commit: {COMMIT}" in epic["body"]
    for key, _ in plan.SHARED:
        assert f"## {key}. " in epic["design"]
        assert f"## {key}. " in ops[shared]["fields"]["design"]
    steward = [op for op in of_kind(ops, "steward") if "parent" not in op]
    assert steward[0]["fields"]["every_hours"] == 24
    assert set(plan.ROUTING) <= set(labels(steward[0]))


def test_day_1_begins_with_a_sample_taken_partly_from_later_days(
    tmp_path: Path,
) -> None:
    sources = made_up(tmp_path)
    settings = json.loads(sources.sprint.read_text())
    settings["batch"] = {"Deep": 5, "Standard": 2, "Plain": 4}
    settings["days"][0]["size"] = 18
    sources.sprint.write_text(json.dumps(settings))
    # Card 35 alone asks a choice among the cards that day 1 would not get.
    path = sources.cards / "cards_1993" / "abc" / "card_35.rs"
    path.write_text(path.read_text().replace("Ability::spell()", "may(x)"))
    ops = cast(list[Op], plan.operations(None, True, False, sources)[0])
    days = [
        plan.filed_batches(op["fields"]["design"])
        for op in ops
        if op["fields"]["title"].startswith("Proven Sprint, day ")
    ]
    sample = days[0][: len(opening.LEVELS)]
    assert [(b.level, len(b.cards)) for b in sample] == [
        ("Deep", 5),
        ("Deep", 5),
        ("Standard", 2),
        ("Plain", 4),
    ]
    assert "Card 35" in sample[0].cards
    every = [name for day in days for batch in day for name in batch.cards]
    assert len(every) == len(set(every))
    # Each day keeps its size although day 1 took cards from the others.
    assert [sum(len(b.cards) for b in day) for day in days] == [18, 9, 9]
    at = [until(op) for op in of_kind(ops, "cards") if op["fields"]["title"][4] == "1"]
    assert at[:4] == [START] * 4 and set(at[4:]) <= {MORNING}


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


def filed_as(ops: list[Op], *closed: int) -> plan.Filed:
    """What Ignite holds once the batch `ops` is filed, with the days `closed` done."""
    designs: dict[int, str] = {}
    for op in ops:
        if found := plan.DAY_TITLE.match(op["fields"]["title"]):
            designs[int(found[1])] = op["fields"]["design"]
    lists = {n: tuple(plan.listed_cards(design)) for n, design in designs.items()}
    return plan.Filed(
        "EPIC",
        frozenset(designs),
        frozenset(c for n, cards in lists.items() if n not in closed for c in cards),
        lists,
        {title: f"EPIC.{i}" for i, title in enumerate(titles(ops))},
        designs,
        frozenset(closed),
    )


def again(
    tmp_path: Path, held: plan.Filed, day: int | None, start: bool = False
) -> list[Op]:
    """A command run once more, over what `held` holds."""
    folder = tmp_path / f"again-{day}-{len(held.tickets)}"
    folder.mkdir()
    return plan.operations(day, start, False, made_up(folder, held))[0]


def test_an_open_day_and_a_filed_start_have_nothing_missing(tmp_path: Path) -> None:
    held = filed_as(start_ops(tmp_path))
    assert again(tmp_path, held, None, start=True) == []
    assert again(tmp_path, held, 2) == []


def test_a_running_batch_keeps_its_cards_and_is_not_filed_twice(tmp_path: Path) -> None:
    held = filed_as(start_ops(tmp_path))
    later = again(tmp_path, held, 4)
    assert not set(cards_of(later)) & held.cards
    assert not set(titles(later)) & set(held.tickets)


def test_a_card_that_slipped_moves_to_a_later_day(tmp_path: Path) -> None:
    # Day 1 closed, and none of its cards lost its line.
    held = filed_as(start_ops(tmp_path), 1)
    later = cards_of(again(tmp_path, held, 4))
    assert set(later) <= set(held.lists[1]) | (
        {f"Card {i:02}" for i in range(36)} - held.cards
    )
    assert set(later) & set(held.lists[1])


def test_a_batch_file_filed_half_is_completed(tmp_path: Path) -> None:
    ops = start_ops(tmp_path)
    whole = filed_as(ops)
    first = next(t for t in whole.tickets if t.startswith("Day 2: cards 1 of "))
    gone = {
        first,
        "Day 2: scenario coverage",
        "Proven Sprint: audit of depth, Jan 16",
    }
    assert gone <= set(whole.tickets)
    kept = {t: i for t, i in whole.tickets.items() if t not in gone}
    held = plan.Filed(
        "EPIC", whole.days, whole.cards, whole.lists, kept, whole.designs, whole.closed
    )
    rest = again(tmp_path, held, None, start=True)
    assert set(titles(rest)) == gone
    batch = rest[titles(rest).index(first)]
    assert batch["parent"] == kept["Proven Sprint, day 2: Made up"]
    assert batch["deps"] == [
        {"on": kept["Day 2: one spelling for each idea of Made up"]}
    ]
    # The close that is filed already waits for the batch that was missing.
    added = [op for op in rest if op["op"] == "dep_add"]
    assert [op["id"] for op in added] == [kept["Day 2: close"]]


def test_the_cards_of_days_1_and_2_given_up_are_spread(tmp_path: Path) -> None:
    held = filed_as(start_ops(tmp_path), 1, 2)
    held = plan.Filed(
        "EPIC",
        frozenset({1, 2}),
        frozenset(),
        {n: held.lists[n] for n in (1, 2)},
        closed=frozenset({1, 2}),
    )
    third = cards_of(again(tmp_path, held, 3))
    (tmp_path / "fourth").mkdir()
    fourth = cards_of(
        plan.operations(4, False, False, made_up(tmp_path / "fourth", held))[0]
    )
    assert len(third) + len(fourth) == 36
    assert abs(len(third) - len(fourth)) <= 1


def test_what_is_open_at_the_end_moves_to_a_standalone_epic() -> None:
    def ticket(
        name: str, kind: str, status: str = "open", **more: object
    ) -> dict[str, object]:
        found = [f"sprint:{kind}", "sprint:proven", "machine:cloud", "tier:light"]
        return {
            "id": name,
            "type": "task",
            "status": status,
            "labels": found,
            **more,
        }

    standing: list[dict[str, str]] = []
    children: dict[str, list[dict[str, Any]]] = {
        "S": [{"id": "S.1", "type": "epic", "status": "open"}],
        "S.1": [
            ticket("S.1.1", "repair"),
            ticket("S.1.2", "cards", "closed"),
            ticket("S.1.3", "close"),
            ticket("S.1.4", "build", "in_progress"),
            ticket("S.1.5", "review"),
        ],
    }
    edges: list[dict[str, str]] = [
        {"src": "S.1.3", "dst": "S.1.1", "kind": "blocks"},
        {"src": "S.1.5", "dst": "S.1.1", "kind": "blocks"},
    ]

    def run(*args: str) -> Any:
        if args[0] == "show":
            return {"edges": edges}
        return standing if "--label" in args else children[args[2]]

    # The first run can only make the epic.
    ops, _ = finish.operations("S", run)
    assert [op["op"] for op in ops] == ["create"]
    assert cast(Op, ops[0]["fields"])["labels"] == ["proven-bug"]
    standing.append(
        {"id": "L", "type": "epic", "status": "open", "title": finish.TITLE}
    )
    ops, told = finish.operations("S", run)
    waits = [(op["op"], op["id"], op.get("on")) for op in ops]
    # Both waits go before any ticket moves, and the one inside the new epic comes back.
    assert waits == [
        ("dep_remove", "S.1.3", "S.1.1"),
        ("dep_remove", "S.1.5", "S.1.1"),
        ("update", "S.1.1", None),
        ("update", "S.1.5", None),
        ("dep_add", "S.1.5", "S.1.1"),
    ]
    assert ops[2]["set"] == {"parent": "L"}
    assert ops[2]["add_labels"] == ["proven-bug"]
    assert ops[2]["remove_labels"] == [
        "sprint:repair",
        "sprint:proven",
        "machine:cloud",
    ]
    assert "S.1.4" in told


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

    found = plan.filed(run)
    assert (found.epic, found.days, found.closed) == ("E", {1, 2}, {1})
    assert found.cards == {"Borrowing, 100 Arrows"}
    assert found.lists == {1: ("Opt",), 2: ("Borrowing, 100 Arrows",)}
    assert found.tickets[plan.EPIC] == "E"
    assert found.designs[2] == design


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
    args = argparse.Namespace(
        day=3, batch=out, start=False, pin_accounts=False, finish=False
    )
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
