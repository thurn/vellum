"""The small filter properties and the same-name removal (`bridge/b14_props.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, statics
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-props.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, field: str = "abilities", edit: tuple[str, str] = ("", "")) -> str:
    """The first ability in `field` of the card, with `edit`'s first piece of the Phase
    JSON replaced by its second."""
    text = json.dumps(CARDS[card])
    assert edit[0] in text
    if edit[0]:
        text = text.replace(edit[0], edit[1])
    entry = cast(Json, json.loads(text))
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(copy.deepcopy(entry), lines.splitlines(), context)
    build = Build(oracle_lines=lines.splitlines())
    raw = cast(list[Json], entry[field])[0]
    if field == "triggers":
        return abilities(raw, build)[0].expression()
    if field == "static_abilities":
        return statics.static(raw, build).expression()
    return ability(raw, build).expression()


def rejection(card: str, edit: tuple[str, str], field: str = "abilities") -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, field, edit)
    return raised.value.node_kind


def test_a_removal_of_the_target_and_its_namesakes_is_one_effect() -> None:
    assert read("echoing calm") == (
        "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::Types(Types::ENCHANTMENT))).effect(&destroy(Objects::And(&target(), "
        "&Objects::Other(&permanents(Filter::All(&["
        "Filter::Types(Types::ENCHANTMENT), Filter::SameNameAs(&target())]))))))"
    )


def test_a_removal_that_forbids_regeneration_is_refused() -> None:
    edit = ('"cant_regenerate": false', '"cant_regenerate": true')
    assert rejection("echoing calm", edit) == ("target_property:SameNameAsParentTarget")


def test_other_than_enchanted_creature_excludes_the_host() -> None:
    assert "Filter::Not(&Filter::OneOf(&Objects::AttachedTo))" in read(
        "kjeldoran pride"
    )


def test_a_negation_of_an_unread_property_is_refused() -> None:
    edit = ('"prop": {"type": "EnchantedBy"}', '"prop": {"type": "NoSuchKind"}')
    assert rejection("kjeldoran pride", edit) == "target_property:Not:NoSuchKind"


def test_any_other_target_has_no_type() -> None:
    assert "TargetSpec::any_target().other()" in read(
        "black panther, most dangerous", "triggers"
    )


def test_a_spell_that_targets_you_or_your_permanent() -> None:
    assert (
        "Filter::Targets { what: &Recipients::Both(Players::You, Objects::All { "
        "zone: Zone::Battlefield, filter: Filter::Whose(&Players::You) }), "
        "only: false }" in read("hindering light")
    )


def test_an_aura_that_restricts_its_hosts_blockers() -> None:
    assert read("invisibility", "static_abilities") == (
        "Ability::rule_change(&blocked_by(Objects::AttachedTo, "
        "BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Wall))))"
    )


def test_cards_from_hand_go_back_on_top() -> None:
    assert "put_back(you(), 2)" in read("brainstone")


def test_a_spell_or_permanent_shares_one_filter() -> None:
    assert (
        "TargetSpec::one(TargetKind::SpellOrPermanent, mana_value_at_least(1))"
        in read("divide by zero")
    )


def test_two_colors_are_one_filter() -> None:
    assert "Filter::Colors(Colors::WHITE.union(Colors::BLUE))" in read("fry")


def test_a_blocked_creature() -> None:
    assert "Filter::Blocked" in read("tattermunge witch")


def test_an_unknown_block_status_is_refused() -> None:
    edit = ('"status": "Blocked"', '"status": "NoSuchKind"')
    assert rejection("tattermunge witch", edit) == "target_property:BlockStatus"


def test_a_target_enchanted_creature_is_any_enchanted_one() -> None:
    assert "Filter::Enchanted { ours: false }" in read("feast of dreams")
