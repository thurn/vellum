"""The readers of permissions to cast and keywords for spells
(`bridge/b13_permits.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-permits.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def static(card: str) -> str:
    entry = copy.deepcopy(CARDS[card])
    lines = str(entry["oracle_text"]).split("\n")
    entry = shapes.card(entry, lines, render_diff.context_of(card, [card]))
    nodes = entry["static_abilities"]
    assert isinstance(nodes, list)
    build = Build(oracle_lines=lines, card_type=entry["card_type"], card_name=card)
    return phase_draft.statics.static(nodes[0], build).expression()


def rule(players: str, what: str, when: str) -> str:
    return (
        f"Ability::rule_change(&RuleChange {{ players: Players::{players}, "
        f"what: Governed::{what}, when: When::{when} }})"
    )


def test_spells_cast_as_though_they_had_flash() -> None:
    assert static("skittering cicada") == rule(
        "You", "CastSpells(Filter::Colorless)", "AsInstant"
    )
    assert static("tidal barracuda") == rule(
        "EachPlayer", "CastSpells(Filter::Any)", "AsInstant"
    )


def test_a_payment_keyword_for_spells() -> None:
    assert static("chief engineer") == rule(
        "You",
        "GrantPayment { spells: Filter::Types(Types::ARTIFACT), "
        "keyword: Keywords::CONVOKE }",
        "AsUsual",
    )


def test_a_card_that_casts_itself() -> None:
    with pytest.raises(Unsupported, match="FromExile"):
        static("misthollow griffin")
    assert static("gravecrawler").startswith(
        "Ability::cast_self_from(Zone::Graveyard).only_if(&Condition::Compare("
    )


def test_permissions_for_a_graveyard() -> None:
    assert static("danitha, new benalia's light") == (
        "Ability::cast_from_graveyard_each_turn(&Filter::AnyOf(&["
        "Filter::Subtype(Subtype::Aura), Filter::Subtype(Subtype::Equipment)]))"
    )
    assert static("ramunap excavator") == rule(
        "You", "PlayLandsFrom(Zone::Graveyard)", "AsUsual"
    )


@pytest.mark.parametrize(
    ("card", "kind"),
    [
        ("hunting velociraptor", "CastWithKeyword:Prowl"),
        (
            "kess, dissident mage",
            "GraveyardCastPermission.graveyard_destination_replacement",
        ),
    ],
)
def test_what_the_vocabulary_cannot_say_is_refused(card: str, kind: str) -> None:
    with pytest.raises(Unsupported) as refused:
        static(card)
    assert refused.value.node_kind == kind
