// Generated from the card store by `just card header`: notes go below the end marker.
//! Renewal {2}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a land.
//! Search your library for a basic land card, put that card onto the battlefield, then shuffle.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Renewal
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::LAND))])
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::ThatCardOntoBattlefield,
            ),
            delay(1),
        ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
