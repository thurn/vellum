"""Pinned Phase entries for keyword actions and rule-change effects."""

from __future__ import annotations

import json
import re
from pathlib import Path
from typing import cast

import pytest

from vellum_tools.phase_draft import Build, Json, Node, Unsupported, ability, triggered
from vellum_tools.phase_draft.effects import effect
from vellum_tools.phase_draft.registry import EFFECTS

FIXTURE: Path = Path(__file__).parent / "fixtures/phase-bridge-b7-effects-actions.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))
RETARGET = (
    "Effect::OnStack(StackEffect::ChangeTargets { of: target(), "
    "how: TargetChange::ChangeTheTarget })"
)


def spell(name: str, index: int = 0) -> Json:
    return cast(list[Json], CARDS[name]["abilities"])[index]


def trigger(name: str, index: int = 0) -> Json:
    return cast(list[Json], CARDS[name]["triggers"])[index]


def execution(name: str, index: int = 0) -> Json:
    return cast(Json, trigger(name, index)["execute"])


def read(raw: Json, build: Build) -> str:
    if isinstance(raw.get("description"), str):
        build.description = str(raw["description"])
    return effect(Node(raw["effect"], "effect"), build, raw.get("duration"))


@pytest.mark.parametrize(
    ("raw", "expected"),
    [
        (execution("bilbo, retired burglar"), "ring_tempts(you())"),
        (spell("pteramander"), "Effect::Adapt(4)"),
        (spell("first day of class"), "learn()"),
        (execution("raffine's informant"), "connives(this())"),
        (
            execution("mob lookout"),
            "Effect::Keyword(&KeywordEffect::Connive { objects: target(), count: Amount::Fixed(1) })",
        ),
        (spell("dewdrop cure"), "Effect::gift_promised(&GIFT_A_CARD)"),
        (spell("crumb and get it"), "Effect::gift_promised(&GIFT_A_FOOD)"),
        (spell("manifest dread"), "manifest_dread(you())"),
        (spell("soul summons"), "Effect::manifest_top(&Players::You, 1)"),
        (
            execution("dream seizer"),
            "Effect::Keyword(&KeywordEffect::Blight { player: Players::You, count: Amount::Fixed(1) })",
        ),
        (spell("into the night"), "Effect::ItBecomes(TimeOfDay::Night)"),
        (
            spell("stomp"),
            "change_rule(&RuleChange { players: Players::EachPlayer, "
            "what: Governed::PreventDamage { combat_only: false }, when: When::Never }, Duration::EndOfTurn)",
        ),
        (
            spell("silence"),
            "change_rule(&RuleChange { players: Players::EachOpponent, "
            "what: Governed::CastSpells(Filter::Any), when: When::Never }, Duration::EndOfTurn)",
        ),
        (
            spell("cataclysm"),
            "keep_by_type_sacrifice_rest(Players::EachPlayer, Filter::Any, "
            "&[Types::ARTIFACT, Types::CREATURE, Types::ENCHANTMENT, Types::LAND])",
        ),
    ],
)
def test_effect_expression(raw: Json, expected: str) -> None:
    assert read(raw, Build()) == expected


def test_clash_consequence_uses_the_existing_effect_reader() -> None:
    drafted = triggered(trigger("adder-staff boggart"))
    assert drafted.effect_expression() == (
        "sequence(&[clash_with_an_opponent(), if_then(if_you_win_the_clash(), "
        "&add_counters(this(), CounterKind::PlusOne, 1))])"
    )
    # Phase loses the controller of the damaged creature on Lash Out.
    with pytest.raises(Unsupported) as error:
        ability(spell("lash out"))
    assert error.value.node_kind == "target:ParentTarget@Controller"


def test_reality_shift_uses_the_exiled_creatures_controller() -> None:
    assert ability(spell("reality shift")).expression() == (
        "Ability::spell().target(&TargetSpec::creature()).effect(&sequence(&[exile(target()), "
        "Effect::manifest_top(&Players::ControllerOf(target()), 1)]))"
    )


def test_gift_and_ring_register_each_created_card_once() -> None:
    build = Build(creating=["&FOOD"], uses={"use crate::tokens::FOOD;"})
    read(spell("crumb and get it"), build)
    read(spell("dewdrop cure"), build)
    read(execution("bilbo, retired burglar"), build)
    read(execution("bilbo, retired burglar", 1), build)
    assert build.creating == [
        "&FOOD",
        "crate::designations::RING_LEVELS[0]",
        "crate::designations::RING_LEVELS[1]",
        "crate::designations::RING_LEVELS[2]",
        "crate::designations::RING_LEVELS[3]",
    ]
    assert build.uses == {
        "use crate::tokens::FOOD;",
        "use crate::tokens::GIFT_A_CARD;",
        "use crate::tokens::GIFT_A_FOOD;",
    }


def test_targeted_connive_uses_the_existing_target_reader() -> None:
    result = triggered(trigger("mob lookout"))
    assert result.targets == (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))",
    )


@pytest.mark.parametrize(
    ("name", "index", "spec"),
    [
        ("deflection", 0, "TargetSpec::spell()"),
        ("shunt", 0, "TargetSpec::spell()"),
        ("ricochet trap", 0, "TargetSpec::spell()"),
        ("redirect lightning", 0, "TargetSpec::spell_or_ability()"),
        ("reroute", 0, "TargetSpec::one(TargetKind::ActivatedAbility, Filter::Any)"),
        ("misdirection", 1, "TargetSpec::spell()"),
    ],
)
def test_retarget_matches_the_stack_ability(name: str, index: int, spec: str) -> None:
    result = ability(spell(name, index))
    assert result.effects == (RETARGET,)
    assert result.targets == (f"{spec}.with_a_single_target()",)


def test_misdirection_matches_the_implemented_retarget() -> None:
    root = FIXTURE.parents[3]
    path = root / "engine/cards/cards_1999/mmq/misdirection.rs"
    rust = re.sub(r"\s+", "", path.read_text(encoding="utf-8"))
    result = ability(spell("misdirection", 1)).expression()
    # Rustfmt adds a trailing comma to the struct literal in the card file.
    assert re.sub(r"\s+", "", result) in rust.replace(",}", "}")


def test_retarget_instant_or_sorcery_to_this_creature() -> None:
    raw = trigger("hydroelectric specimen")
    build = Build(description=str(raw["description"]))
    assert read(execution("hydroelectric specimen"), build) == (
        "Effect::OnStack(StackEffect::ChangeTargets { of: target(), "
        "how: TargetChange::ChangeOneTo(Objects::This) })"
    )
    assert build.targets == [
        "TargetSpec::one(TargetKind::Spell, instant_or_sorcery()).with_a_single_target()",
    ]


def test_lose_the_game_preserves_the_player() -> None:
    assert ability(spell("door to nothingness")).expression() == (
        'Ability::activated(Cost::of(mana("{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}"), '
        "&[CostPart::TAP, CostPart::SACRIFICE])).target(&TargetSpec::player())"
        ".effect(&lose_game(target_player()))"
    )
    phage = trigger("phage the untouchable", 2)
    build = Build(description=str(phage["description"]))
    assert (
        read(execution("phage the untouchable", 2), build) == "lose_game(that_player())"
    )


@pytest.mark.parametrize(
    ("raw", "kind"),
    [
        (
            cast(Json, spell("lethal scheme")["sub_ability"]),
            "effect:Connive.target",
        ),
        (execution("mask of the schemer"), "effect:Connive.target"),
        (spell("fierce invocation"), "effect:Manifest.followup"),
        (spell("torchling", 2), "effect:ChangeTargets.scope"),
        (spell("divert"), "effect:ChangeTargets.description"),
        (execution("muck drubb"), "filters:TargetsOnly"),
        (
            cast(Json, execution("ricochet")["sub_ability"]),
            "effect:ChangeTargets.forced_to:ParentTarget",
        ),
        (spell("courageous resolve", 1), "effect:LoseTheGame.description"),
        (spell("orim's chant"), "restriction:CantCastSpells"),
        (spell("avatar's wrath", 1), "restriction:CastOnlyFromZones"),
        (cast(Json, spell("combust")["sub_ability"]), "AddRestriction.scope"),
        (spell("questing beast"), "AddRestriction.scope"),
        (
            spell("tragic arrogance"),
            "effect:ChooseAndSacrificeRest.chooser_scope:ControllerForAll",
        ),
    ],
)
def test_effects_reject_incomplete_or_different_rules(raw: Json, kind: str) -> None:
    with pytest.raises(Unsupported) as error:
        read(raw, Build())
    assert error.value.node_kind == kind


def test_clash_with_two_followups_is_rejected() -> None:
    with pytest.raises(Unsupported) as error:
        ability(spell("whirlpool whelm"))
    assert error.value.node_kind == "effect:Clash.sub_ability"


def test_aura_manifest_reference_is_rejected_even_when_phase_drops_the_attachment() -> (
    None
):
    raw = trigger("cloudform")
    build = Build(description=str(raw["description"]))
    with pytest.raises(Unsupported) as error:
        read(cast(Json, execution("cloudform")["sub_ability"]), build)
    assert error.value.node_kind == "effect:Manifest.followup"


def test_exert_as_a_cost_is_rejected() -> None:
    with pytest.raises(Unsupported) as error:
        ability(spell("angel of condemnation", 1))
    assert error.value.node_kind == "cost:Exert"


@pytest.mark.parametrize(
    "name", ["leyline of sanctity", "leyline of the void", "gemstone caverns"]
)
def test_begin_game_stays_with_the_ability_composer(name: str) -> None:
    with pytest.raises(Unsupported, match="ability.kind: unsupported 'BeginGame'"):
        ability(spell(name))


def test_sacrifice_rest_selects_the_right_players_and_nonland_permanents() -> None:
    raw = trigger("cataclysmic gearhulk")
    expected = (
        "Filter::Not(&Filter::Types(Types::LAND)), "
        "&[Types::ARTIFACT, Types::CREATURE, Types::ENCHANTMENT, Types::PLANESWALKER])"
    )
    build = Build(description=str(raw["description"]))
    assert read(execution("cataclysmic gearhulk"), build) == (
        f"keep_by_type_sacrifice_rest(Players::EachPlayer, {expected}"
    )
    assert read(spell("ajani, nacatl avenger", 2), Build()) == (
        f"keep_by_type_sacrifice_rest(Players::EachOpponent, {expected}"
    )


def test_sacrifice_chain_waits_for_the_composer_to_read_player_scope() -> None:
    with pytest.raises(Unsupported, match=r"ability\.player_scope"):
        triggered(trigger("cataclysmic gearhulk"))


def test_optional_clash_instruction() -> None:
    raw = trigger("sentry oak")
    text = str(raw["description"]).partition(" If you win,")[0]
    assert read(execution("sentry oak"), Build(description=text)) == (
        "may(you(), &clash_with_an_opponent())"
    )


def test_effects_are_registered() -> None:
    assert {
        "RingTemptsYou",
        "Adapt",
        "Learn",
        "Clash",
        "Connive",
        "GiftDelivery",
        "ManifestDread",
        "Manifest",
        "BlightEffect",
        "SetDayNight",
        "ChangeTargets",
        "LoseTheGame",
        "AddRestriction",
        "ChooseAndSacrificeRest",
    } <= set(EFFECTS)
