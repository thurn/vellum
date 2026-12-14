"""Amplify and tribute: Phase's keywords as Vellum's keyword abilities, tribute's repeated
replacement, and its "if tribute wasn't paid" condition."""

import copy
import json
import re
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Node, Unsupported

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b6-tribute-amplify.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def build_of(name: str) -> Build:
    """The build of the card's face: its Oracle lines without reminder text."""
    text = CARDS[name]["oracle_text"]
    assert isinstance(text, str)
    return Build(
        oracle_lines=[re.sub(r" \(.*\)$", "", line) for line in text.splitlines()]
    )


def keyword_of(name: str, keyword: str) -> dict[str, object]:
    keywords = CARDS[name]["keywords"]
    assert isinstance(keywords, list)
    for value in keywords:
        if isinstance(value, dict) and keyword in value:
            return value
    raise AssertionError(f"{name} has no {keyword}")


def read(name: str, keyword: str, build: Build) -> tuple[str, str]:
    result = phase_draft.keywords.keyword(keyword_of(name, keyword), build)
    assert result is not None and not isinstance(result, str)
    return result.expression(), build.description


def replacement_of(name: str) -> dict[str, object]:
    replacements = CARDS[name]["replacements"]
    assert isinstance(replacements, list) and len(replacements) == 1
    value = replacements[0]
    assert isinstance(value, dict)
    return value


def test_amplify_is_one_ability() -> None:
    build = build_of("Aven Warhawk")
    assert read("Aven Warhawk", "Amplify", build) == (
        "Ability::amplify(1)",
        "Amplify 1",
    )
    assert build.drops == []


def test_amplify_three() -> None:
    build = build_of("Kilnmouth Dragon")
    assert read("Kilnmouth Dragon", "Amplify", build) == (
        "Ability::amplify(3)",
        "Amplify 3",
    )


def test_amplify_beyond_vellums_largest_n_is_rejected() -> None:
    with pytest.raises(Unsupported, match="out of range"):
        phase_draft.keywords.keyword({"Amplify": 11}, build_of("Aven Warhawk"))


def test_tribute_consumes_its_replacement() -> None:
    build = build_of("Thunder Brute")
    assert read("Thunder Brute", "Tribute", build) == (
        "Ability::tribute(3)",
        "Tribute 3",
    )
    assert len(build.drops) == 1
    assert build.drops[0]("replacements", replacement_of("Thunder Brute"))


def test_a_tribute_replacement_whose_count_differs_is_not_consumed() -> None:
    build = build_of("Thunder Brute")
    read("Thunder Brute", "Tribute", build)
    other = copy.deepcopy(replacement_of("Thunder Brute"))
    execute = other["execute"]
    assert isinstance(execute, dict)
    execute["sub_ability"]["effect"]["count"] = 2
    assert not build.drops[0]("replacements", other)
    with pytest.raises(Unsupported):
        phase_draft.replacement(other, build)


def test_tribute_not_paid_gates_the_enters_trigger() -> None:
    triggers = CARDS["Snake of the Golden Grove"]["triggers"]
    assert isinstance(triggers, list)
    drafted = phase_draft.triggers.abilities(
        triggers[0], build_of("Snake of the Golden Grove")
    )
    assert [ability.expression() for ability in drafted] == [
        "Ability::triggered(&Trigger::ENTERS)"
        ".only_if(&Condition::TributeNotPaid)"
        ".effect(&gain_life(you(), 4))"
    ]


def test_tribute_not_paid_is_a_condition() -> None:
    reader = phase_draft.registry.CONDITIONS.reader("TributeNotPaid")
    assert reader(Node({"type": "TributeNotPaid"}, "condition"), Build()) == (
        "Condition::TributeNotPaid"
    )


def test_tribute_not_paid_on_a_static_is_rejected() -> None:
    reader = phase_draft.registry.GATES.reader("TributeNotPaid")
    with pytest.raises(Unsupported, match="only on a triggered ability"):
        reader(
            Node({"type": "TributeNotPaid"}, "condition"),
            Build(),
            "Ability::rule_change(&RULE)",
        )
