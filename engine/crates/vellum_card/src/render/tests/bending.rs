//! Airbend, the bending acts, waterbending {X} and an additional cost no keyword names, in the
//! words of the cards that have them.

use crate::effect::build::{airbend, draw, permit_cast, target, you};
use crate::filter::Filter;
use crate::render::{render_ability, render_casting_option};
use crate::trigger::{Act, Acts};
use crate::{
    Ability, CardDef, CastTerms, CastingKind, CastingOption, Condition, Cost, CostPart, Duration,
    Effect, Face, FaceIx, Objects, Players, TargetKind, TargetSpec, Trigger, Types, mana,
};

static DRAW: Effect = draw(you(), 1);

/// Airbending Lesson's "Airbend target nonland permanent."
#[test]
fn airbend_renders_as_the_card_says() {
    static AIRBEND: Effect = airbend(target());
    static NONLAND: TargetSpec = TargetSpec::permanent(Filter::Not(&Filter::Types(Types::LAND)));
    assert_eq!(
        render_ability(&Ability::spell().target(&NONLAND).effect(&AIRBEND)),
        "Airbend target nonland permanent."
    );
}

/// What airbend's permission says, as its reminder text means it.
#[test]
fn a_cost_paid_instead_of_the_mana_cost_renders() {
    static CARD: TargetSpec = TargetSpec::one(TargetKind::GraveyardCard, Filter::Any);
    static PERMIT: Effect = permit_cast(
        Players::OwnerOf(Objects::Target(crate::SpecIx::new(0))),
        target(),
        Duration::EndOfTurn,
        CastTerms::AIRBENT,
    );
    let text = render_ability(&Ability::spell().target(&CARD).effect(&PERMIT));
    assert!(
        text.ends_with(" this turn by paying {2} rather than its mana cost."),
        "{text}"
    );
}

/// "Whenever you airbend" and so on, and Avatar Aang's trigger, which names all four.
#[test]
fn the_bending_acts_render_as_the_cards_say() {
    static THEY: Trigger = Trigger::player_acts(Players::EachOpponent, Acts::of(Act::Airbends));
    static YOU: [(Trigger, &str); 5] = [
        (
            Trigger::player_acts(Players::You, Acts::of(Act::Airbends)),
            "Whenever you airbend, draw a card.",
        ),
        (
            Trigger::player_acts(Players::You, Acts::of(Act::Earthbends)),
            "Whenever you earthbend, draw a card.",
        ),
        (
            Trigger::player_acts(Players::You, Acts::of(Act::Firebends)),
            "Whenever you firebend, draw a card.",
        ),
        (
            Trigger::player_acts(Players::You, Acts::of(Act::Waterbends)),
            "Whenever you waterbend, draw a card.",
        ),
        (
            Trigger::player_acts(Players::You, Acts::BENDS),
            "Whenever you waterbend, earthbend, firebend, or airbend, draw a card.",
        ),
    ];
    for (trigger, says) in &YOU {
        assert_eq!(
            render_ability(&Ability::triggered(trigger).effect(&DRAW)),
            *says
        );
    }
    assert_eq!(
        render_ability(&Ability::triggered(&THEY).effect(&DRAW)),
        "Whenever an opponent airbends, draw a card."
    );
}

/// "Waterbend {X}: ...", as an activation cost.
#[test]
fn waterbending_x_renders_as_the_card_says() {
    const COST: Cost = Cost::of(mana("{X}"), &[CostPart::waterbend_x()]);
    assert_eq!(
        render_ability(&Ability::activated(COST).effect(&DRAW)),
        "Waterbend {X}: Draw a card."
    );
}

/// The additional costs a spell offers with no keyword: Flood the Engine's "you may waterbend
/// {2}", one of mana, and one of an action.
#[test]
fn an_unnamed_additional_cost_renders_as_the_card_says() {
    static INSTEAD: Effect =
        crate::effect::build::if_then(Condition::Paid(CastingKind::Additional), &DRAW);
    static PLAIN: CardDef = crate::definition::card("Test", &[Face::EMPTY.types(Types::SORCERY)]);
    const TWO: &[CostPart] = &[CostPart::waterbend(2)];
    const X: &[CostPart] = &[CostPart::waterbend_x()];
    const ARTIFACT: &[CostPart] = &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))];
    for (cost, parts, pay) in [
        ("{2}", TWO, "waterbend {2}"),
        ("{X}", X, "waterbend {X}"),
        ("{2}{R}", &[], "pay {2}{R}"),
        ("", ARTIFACT, "sacrifice an artifact"),
    ] {
        let cost = if cost.is_empty() {
            crate::ManaCost::NONE
        } else {
            mana(cost)
        };
        let option = CastingOption::Additional { cost, parts };
        assert_eq!(option.kind(), Some(CastingKind::Additional));
        assert!(!option.is_alternative());
        assert_eq!(
            render_casting_option(&PLAIN, FaceIx::FRONT, option).as_deref(),
            Some(format!("As an additional cost to cast this spell, you may {pay}.").as_str())
        );
    }
    assert_eq!(
        render_ability(&Ability::spell().effect(&INSTEAD)),
        "If this spell's additional cost was paid, draw a card."
    );
}
