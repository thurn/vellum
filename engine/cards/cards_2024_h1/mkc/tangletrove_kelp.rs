// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangletrove Kelp {5}{U}{U}
//! Artifact Creature — Clue Plant, 6/6
//!
//! Ward {2}
//! At the beginning of each combat, other Clues you control become 6/6 Plant creatures in addition
//! to their other types until end of turn.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TangletroveKelp
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Clue),
            ]))),
            &[
                Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Plant),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
