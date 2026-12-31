"""`card diverge` and its checks, on a small fake oracle report and rules text."""

import json
from pathlib import Path
from types import SimpleNamespace
from typing import cast

import pytest

from vellum_tools import card_diverge, oracle_lists, oracle_summary

RULES = {
    "R70123b": "If a player is searching a hidden zone for cards with a stated quality,"
    " that player isn't required to find some or all of those cards. Example: skipped.",
}
KEY = ("Spellseeker", "finds nothing")
CODE = "Mage.Sets/src/mage/cards/s/Spellseeker.java#Spellseeker"
FORGE_CODE = "forge-gui/res/cardsfolder/s/spellseeker.txt#T"


def scenario(status: str) -> dict[str, object]:
    return {"card": KEY[0], "name": KEY[1], "status": status}


def report(xmage: str, forge: str | None) -> dict[str, dict[str, object]]:
    found: dict[str, dict[str, object]] = {"xmage": {"scenarios": [scenario(xmage)]}}
    found["forge"] = {"scenarios": [scenario(forge)] if forge else []}
    return found


def judge(
    found: dict[str, dict[str, object]], oracle: str = "xmage", rule: str = "701.23b"
) -> dict[str, str]:
    evidence = {"code": CODE if oracle == "xmage" else FORGE_CODE}
    return card_diverge.judge(
        found, *KEY, oracle, rule, "it must find one", RULES, evidence
    )


def test_writes_an_entry_when_the_other_oracle_agrees() -> None:
    entry = judge(report("fail", "pass"))
    assert entry["oracle"] == "xmage"
    assert entry["cr"] == (
        "CR 701.23b (https://yawgatog.com/resources/magic-rules/#R70123b): "
        '"If a player is searching a hidden zone for cards with a stated quality,'
        " that player isn't required to find some or all of those cards.\""
    )
    assert card_diverge.problems([entry], RULES) == []


@pytest.mark.parametrize(
    ("found", "why"),
    [
        (report("fail", "fail"), "definition is wrong"),
        (report("fail", None), "did not play"),
        (report("fail", "unsupported"), "did not play"),
        (report("fail", "allowlisted"), "did not play"),
        (report("pass", "pass"), "nothing to record"),
        (report("allowlisted", "pass"), "already has an entry"),
    ],
)
def test_refuses_without_the_other_oracle_agreeing(
    found: dict[str, dict[str, object]], why: str
) -> None:
    with pytest.raises(card_diverge.Refused, match=why):
        judge(found)


def test_a_rules_bug_stands_alone_when_xmage_lacks_the_card(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    sets = tmp_path / "Mage.Sets" / "src" / "mage" / "sets"
    sets.mkdir(parents=True)
    (sets / "Strixhaven.java").write_text(
        'cards.add(new SetCardInfo("Opt", 1));\n'
        'cards.add(new SetCardInfo("Spellseeker", 2));\n'
        'unfinished = Arrays.asList("Spellseeker");\n'
        "cards.removeIf(c -> unfinished.contains(c.getName()));\n"
    )
    monkeypatch.setattr(card_diverge.xmage_classes, "checkout", lambda: tmp_path)
    found = report("unsupported", "fail")
    why = (*KEY, "forge", "701.23b", "it finds one", RULES)
    entry = card_diverge.judge(found, *why, {"code": FORGE_CODE})
    assert entry["oracle"] == "forge"
    with pytest.raises(card_diverge.Refused, match="did not play"):
        card_diverge.judge(found, *why, {"kind": "unproven"})

    path = tmp_path / "divergences.json"
    path.write_text("[]\n")
    monkeypatch.setattr(card_diverge, "DIVERGENCES", path)
    run = report("unsupported", "allowlisted")
    # An unconfirmed entry still needs the other oracle.
    assert card_diverge.faults(run)
    card_diverge.write(path, entry)
    assert card_diverge.faults(run) == []

    # XMage implements the card, or has no checkout to say: the entry needs its pass again.
    (sets / "Strixhaven.java").write_text(
        'cards.add(new SetCardInfo("Spellseeker", 2));'
    )
    assert card_diverge.faults(run)
    (sets / "Strixhaven.java").unlink()
    with pytest.raises(card_diverge.Refused, match="did not play"):
        card_diverge.judge(found, *why, {"code": FORGE_CODE})


def test_refuses_a_rule_outside_the_pinned_release() -> None:
    with pytest.raises(card_diverge.Refused, match="not a rule"):
        judge(report("fail", "pass"), rule="999.9z")


def test_blames_forge_when_xmage_agrees() -> None:
    assert judge(report("pass", "fail"), "forge")["oracle"] == "forge"


def test_check_fails_a_hand_edited_entry() -> None:
    entry = judge(report("fail", "pass"))
    assert card_diverge.problems([entry], RULES) == []
    for edit in (
        {"cr": entry["cr"].replace("isn't required", "is required")},
        {"scenario": "*"},
        {"oracle": "mtgo"},
    ):
        assert card_diverge.problems([{**entry, **edit}], RULES)
    assert card_diverge.problems([entry, entry], RULES)
    assert card_diverge.problems([{**entry, "extra": "x"}], RULES)


@pytest.mark.parametrize(
    "code",
    [
        "Mage.Tests/src/test/java/org/mage/test/player/TestPlayer.java#choose",
        "forge-ai/src/main/java/forge/ai/ComputerUtilMana.java#payManaCost",
        "Mage.Sets/src/../../Mage.Tests/TestPlayer.java#choose",
        "tools/oracles/VellumXmageRunner.java#run",
        "Mage.Sets/src/mage/cards/s/Spellseeker.java",
    ],
)
def test_a_rules_bug_names_the_oracles_own_rules_code(code: str) -> None:
    entry = judge(report("fail", "pass"))
    assert card_diverge.problems([{**entry, "code": code}], RULES)


def test_an_unconfirmed_entry_has_a_kind_and_is_in_one_file() -> None:
    bug = judge(report("fail", "pass"))
    unconfirmed = {k: v for k, v in bug.items() if k != "code"} | {"kind": "harmless"}
    assert card_diverge.all_problems([], [unconfirmed], RULES) == []
    assert card_diverge.all_problems([unconfirmed], [], RULES)
    assert card_diverge.all_problems([], [{**unconfirmed, "kind": "harness"}], RULES)
    assert card_diverge.all_problems([bug], [unconfirmed], RULES)


def test_code_turns_an_unconfirmed_entry_into_a_rules_bug() -> None:
    found = report("allowlisted", "pass")
    why = (*KEY, "xmage", "701.23b", "it must find one", RULES)
    entry = card_diverge.judge(found, *why, {"code": CODE}, unconfirmed=True)
    assert entry["code"] == CODE
    with pytest.raises(card_diverge.Refused, match="already has an entry"):
        card_diverge.judge(found, *why, {"kind": "harmless"}, unconfirmed=True)


def test_oracle_run_fails_unbacked_and_stale_entries() -> None:
    assert card_diverge.faults(report("allowlisted", "pass")) == []
    assert card_diverge.faults(report("allowlisted", "fail"))
    assert card_diverge.faults(report("allowlisted", None))
    stale = report("pass", "pass")
    stale["xmage"]["scenarios"][0]["stale_allowlist"] = True  # type: ignore[index]
    assert card_diverge.faults(stale)


def test_write_appends_the_entry(tmp_path: Path) -> None:
    path = tmp_path / "divergences.json"
    path.write_text("[]\n")
    entry = judge(report("fail", "pass"))
    card_diverge.write(path, entry)
    assert oracle_lists.entries(path) == [entry]


def test_an_entry_follows_its_renumbered_scenario(tmp_path: Path) -> None:
    path = tmp_path / "divergences.json"
    entry: dict[str, str] = judge(report("fail", "pass")) | {
        "scenario": "generated 1: attack"
    }
    path.write_text("[]\n")
    card_diverge.write(path, entry)
    allowed: dict[str, oracle_summary.Divergence] = oracle_summary.divergences(
        path, "xmage"
    )

    def played(status: str, *names: str) -> list[dict[str, object]]:
        results = [
            cast(
                dict[str, object],
                {"card": entry["card"], "name": n, "status": status, "failures": []},
            )
            for n in names
        ]
        summary = oracle_summary.summarize(results, [], allowed)
        return cast(list[dict[str, object]], summary["scenarios"])

    found = played("fail", "generated 2: attack", "generated 3: block")
    assert [s["status"] for s in found] == ["allowlisted", "fail"]
    assert card_diverge.lists(path, (entry["card"], "generated 2: attack", "xmage"))
    assert not card_diverge.lists(path, (entry["card"], "generated 1: block", "xmage"))


def test_a_shared_entry_is_stale_only_when_no_matched_scenario_fails(
    tmp_path: Path,
) -> None:
    path = tmp_path / "divergences.json"
    entry: dict[str, str] = judge(report("fail", "pass")) | {
        "scenario": "generated 1: attack"
    }
    path.write_text("[]\n")
    card_diverge.write(path, entry)
    name, first, second = entry["card"], "generated 2: attack", "generated 3: attack"
    rows: list[dict[str, object]] = [
        {"card": name, "name": first, "status": "pass"},
        {"card": name, "name": second, "status": "fail", "failures": ["x"]},
    ]
    allowed: dict[str, oracle_summary.Divergence] = oracle_summary.divergences(
        path, "xmage"
    )
    summary = oracle_summary.summarize(rows, [], allowed)
    assert summary["stale_allowlist"] == 0
    with pytest.raises(card_diverge.Refused, match="still fails"):
        card_diverge.remove_stale(path, {"xmage": summary}, name, first, "xmage")

    rows[1]["status"] = "pass"
    summary = oracle_summary.summarize(rows, [], allowed)
    assert summary["stale_allowlist"] == 2
    card_diverge.remove_stale(path, {"xmage": summary}, name, first, "xmage")
    assert oracle_lists.entries(path) == []


def test_remove_requires_the_named_oracle_to_pass(tmp_path: Path) -> None:
    path = tmp_path / "divergences.json"
    entry = {
        "card": "Lure",
        "scenario": "blocks",
        "oracle": "forge",
        "cr": "rule",
        "reason": "reason",
    }
    path.write_text(json.dumps([entry]))
    report = {
        "forge": {"scenarios": [{"card": "Lure", "name": "blocks", "status": "fail"}]}
    }
    with pytest.raises(card_diverge.Refused):
        card_diverge.remove_stale(path, report, "Lure", "blocks", "forge")
    report["forge"]["scenarios"][0]["status"] = "pass"
    card_diverge.remove_stale(path, report, "Lure", "blocks", "forge")
    assert json.loads(path.read_text()) == []


def test_oracle_report_reads_json_before_a_stale_warning(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    path = tmp_path / "oracle.json"
    expected = report("pass", "pass")
    path.write_text(json.dumps(expected))
    result = SimpleNamespace(
        stdout=json.dumps({"report": str(path)}) + "\noracle: divergence: stale\n",
        stderr="",
    )
    monkeypatch.setattr(card_diverge.card_check, "command", lambda *_args: result)
    assert card_diverge.oracle_report("Lure") == expected
