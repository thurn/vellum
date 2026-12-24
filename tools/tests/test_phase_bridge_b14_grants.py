"""The readers of granted keywords and flashback (`bridge/b14_grants.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, compose, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-grants.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def shaped(card: str) -> tuple[dict[str, object], Build]:
    raw = copy.deepcopy(CARDS[card])
    lines = str(raw["oracle_text"]).split("\n")
    build = Build(oracle_lines=lines, card_type=raw["card_type"])
    return shapes.card(raw, lines, render_diff.Context(())), build


def node(entry: dict[str, object], field: str) -> dict[str, object]:
    return cast(list[dict[str, object]], entry[field])[0]


def static(card: str) -> tuple[str, list[str]]:
    entry, build = shaped(card)
    ability = phase_draft.statics.static(node(entry, "static_abilities"), build)
    return ability.expression(), build.grants


def test_granted_melee_is_an_ability_of_the_face() -> None:
    drafted, grants = static("adriana, captain of the guard")
    assert drafted == (
        "Ability::static_ability(&LayerSpec { affected: Objects::Other(&permanents("
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))), "
        "condition: None, modifications: &[Modification::grant(0)] })"
    )
    assert grants == ["Ability::MELEE"]


def test_granted_ward_names_the_cost_the_sentence_prints() -> None:
    _, grants = static("bronze guardian")
    assert grants == ['Ability::ward(Cost::mana(mana("{2}")))']


def test_granted_afflict_names_its_number() -> None:
    _, grants = static("cyberman patrol")
    assert grants == ["Ability::afflict(3)"]


def test_granted_flanking_is_a_flag_and_an_ability() -> None:
    drafted, grants = static("sidewinder sliver")
    assert (
        "modifications: &[Modification::AddKeywords(Keywords::FLANKING), "
        "Modification::grant(0)]"
    ) in drafted
    assert grants == ["Ability::flanking()"]


def test_a_granted_ability_may_name_a_static_of_its_own() -> None:
    drafted, grants = static("resonating lute")
    assert "Modification::grant(0)" in drafted
    assert len(grants) == 1 and "spent_only(&SPENT_ONLY_0)" in grants[0]


@pytest.mark.parametrize(
    "card, keyword",
    [
        ("bronze guardian", {"Ward": {"type": "NoSuchKind"}}),
        ("cyberman patrol", "Nope"),
    ],
)
def test_an_unknown_keyword_is_refused(card: str, keyword: object) -> None:
    entry, build = shaped(card)
    grant = node(entry, "static_abilities")
    cast(list[dict[str, object]], grant["modifications"])[0]["keyword"] = keyword
    with pytest.raises(Unsupported):
        phase_draft.statics.static(grant, build)


def test_a_keyword_whose_cost_the_sentence_does_not_print_is_refused() -> None:
    entry, build = shaped("bronze guardian")
    grant = node(entry, "static_abilities")
    grant["description"] = "artifacts you control have ward {3}."
    with pytest.raises(Unsupported) as refused:
        phase_draft.statics.static(grant, build)
    assert refused.value.node_kind == "AddKeyword:Ward.cost"


@pytest.mark.parametrize(
    "card, expression",
    [
        ("recoup", "gain_flashback(target())"),
        (
            "past in flames",
            "gain_flashback(Objects::All { zone: Zone::Graveyard, filter: "
            "Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]) })",
        ),
    ],
)
def test_gaining_flashback(card: str, expression: str) -> None:
    entry, build = shaped(card)
    drafted = compose.ability(node(entry, "abilities"), build)
    assert drafted.effects == (expression,)


def test_flashback_for_another_duration_is_refused() -> None:
    entry, build = shaped("recoup")
    ability = node(entry, "abilities")
    ability["duration"] = "NoSuchKind"
    cast(dict[str, object], ability["effect"])["duration"] = "NoSuchKind"
    with pytest.raises(Unsupported):
        compose.ability(ability, build)
