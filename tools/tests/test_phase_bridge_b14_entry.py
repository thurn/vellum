"""How a card enters after a search or return (`bridge/b14_entry.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-entry.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str, raw: dict[str, object] | None = None) -> str:
    raw = copy.deepcopy(raw or CARDS[card])
    name = str(raw["name"])
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(name, [name], False)
    entry = shapes.card(raw, lines, context)
    node = cast(list[object], entry[field])[0]
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        return phase_draft.triggers.read(node, build)[-1].expression()
    return phase_draft.compose.ability(node, build).expression()


@pytest.mark.parametrize(
    ("card", "field", "expected"),
    [
        (
            "cloudshift",
            "abilities",
            "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, "
            "Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Whose(&Players::You)]))).effect(&sequence(&[exile(target()),"
            " put_onto_battlefield(&onto_battlefield_under(those(), you()))]))",
        ),
        (
            "planar incision",
            "abilities",
            "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, "
            "Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types:"
            ":CREATURE)]))).effect(&sequence(&[exile(target()), "
            "put_onto_battlefield(&PutOnto { counters: &[(CounterKind::PlusOne, "
            "Amount::Fixed(1))], ..onto_battlefield(those()) })]))",
        ),
        (
            "thunderbolts conspiracy",
            "triggers",
            "Ability::triggered(&TRIGGER_0).effect(&put_onto_battlefield(&PutOnto"
            " { counters: &[(CounterKind::Finality, Amount::Fixed(1))], changed: "
            "&[Modification::AddSubtype(Subtype::Hero)], "
            "..onto_battlefield(that_card()) }))",
        ),
        (
            "excava, the risen past",
            "triggers",
            "Ability::triggered(&Trigger::ATTACKS).target(&TargetSpec::up_to_one("
            "TargetKind::GraveyardCard, "
            "Filter::AnyOf(&[Filter::All(&[Filter::Types(Types::ARTIFACT), "
            "Filter::Whose(&Players::You), mana_value_at_most(3)]), "
            "Filter::All(&[Filter::Types(Types::CREATURE), "
            "Filter::Whose(&Players::You), mana_value_at_most(3)]), "
            "Filter::All(&[Filter::Types(Types::ENCHANTMENT), "
            "Filter::Not(&Filter::Subtype(Subtype::Aura)), "
            "Filter::Whose(&Players::You), "
            "mana_value_at_most(3)])]))).effect(&put_onto_battlefield(&PutOnto { "
            "counters: &[(CounterKind::Finality, Amount::Fixed(1))], changed: "
            "&[Modification::AddSubtype(Subtype::Spirit), "
            "Modification::AddTypes(Types::CREATURE), "
            "Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)), "
            "Modification::AddKeywords(Keywords::FLYING)], "
            "..onto_battlefield(target()) }))",
        ),
        (
            "ghalta, stampede tyrant",
            "triggers",
            "when_enters(&sequence(&[may_choose_hidden(you(), "
            "cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)), "
            "Prompt::new(Purpose::Look).any_number().places(Place::Battlefield, "
            "Place::None)), put_onto_battlefield(&onto_battlefield(those()))]))",
        ),
        (
            "lat-nam's legacy",
            "abilities",
            "Ability::spell().effect(&sequence(&[sequence(&[choose_cards(you(), "
            "cards_in(Zone::Hand, &you(), Filter::Any), 1), shuffle_into(you(), "
            "those())]), if_then(Condition::Did, &delay($DELAYED0))]))",
        ),
        (
            "kukemssa serpent",
            "abilities",
            'Ability::activated(Cost::of(mana("{U}"), &[CostPart::sacrifice(Filte'
            "r::Subtype(Subtype::Island))])).target(&TargetSpec::one(TargetKind::"
            "Permanent, Filter::All(&[Filter::Types(Types::LAND), "
            "Filter::Whose(&Players::EachOpponent)]))).effect(&modify(target(), "
            "&[Modification::SetLandTypes(BasicLandTypes::ISLAND)], "
            "Duration::EndOfTurn))",
        ),
        (
            "abstruse interference",
            "abilities",
            "Ability::spell().target(&TargetSpec::spell()).effect(&sequence(&[unl"
            'ess_its_controller_pays(&counter(target()), mana("{1}")), '
            "create_tokens(you(), &ELDRAZI_SCION, 1)]))",
        ),
    ],
)
def test_drafts(card: str, field: str, expected: str) -> None:
    assert draft(card, field) == expected


def test_refuses_a_counter_the_text_does_not_say() -> None:
    raw = copy.deepcopy(CARDS["planar incision"])
    raw["oracle_text"] = str(raw["oracle_text"]).replace("+1/+1", "stun")
    ability = cast(list[dict[str, object]], raw["abilities"])[0]
    ability["description"] = raw["oracle_text"]
    with pytest.raises(Unsupported) as error:
        draft("planar incision", "abilities", raw)
    assert error.value.node_kind == "effect.enter_with_counters"
