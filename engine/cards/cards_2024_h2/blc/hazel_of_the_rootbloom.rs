// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazel of the Rootbloom {2}{B}{G}
//! Legendary Creature — Squirrel Druid, 3/5
//!
//! {T}, Pay 2 life, Tap X untapped tokens you control: Add X mana in any combination of colors.
//! At the beginning of your end step, create a token that's a copy of target token you control. If
//! that token is a Squirrel, instead create two tokens that are copies of it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const YOUR_TOKEN: Filter = Filter::All(&[Filter::Whose(&Players::You), Filter::Token]);

pub static CARD: CardDef = Printed::HazelOfTheRootbloom
    .abilities(&[
        Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::Life(2),
                CostPart::tap_x(YOUR_TOKEN),
            ]),
            &[Term::counted_each_of(0b1_1111, Amount::X)],
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(TargetKind::Permanent, YOUR_TOKEN))
            .effect(&if_else(
                Condition::Is(target(), Filter::Subtype(Subtype::Squirrel)),
                &create_copies_arriving(you(), target(), Amount::Fixed(2), None, &Arrival::NONE),
                &create_copy(you(), target()),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Token)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAZEL: &str = Card::HazelOfTheRootbloom;
    const SQUIRREL: &str = "Squirrel Token";
    const TREASURE: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Hazel creates two copies of a Squirrel token at her player's end step")
            .interaction(&[Card::Chitterspitter])
            .battlefield(P0, &[HAZEL])
            .permanents(P0, &[Permanent::token(SQUIRREL)])
            .library(P1, &[Card::Chitterspitter])
            .at(1, P0, TurnStep::PostcombatMain)
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(SQUIRREL, 3),
            ]),
        Scenario::new("Hazel creates one copy of a token that is no Squirrel")
            .interaction(&[Card::StrikeItRich])
            .battlefield(P0, &[HAZEL])
            .permanents(P0, &[Permanent::token(TREASURE)])
            .library(P1, &[Card::StrikeItRich])
            .at(1, P0, TurnStep::PostcombatMain)
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(TREASURE, 2),
            ]),
    ];
}
