// Generated from the card store by `just card header`: notes go below the end marker.
//! Eccentric Pestfinder {2}{B}{G}
//! Creature — Troll Druid, 5/5
//!
//! Trample
//! At the beginning of each end step, if you gained life this turn, this creature becomes prepared.
//! (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Turn Stones {B}{G}
//! Sorcery
//!
//! For each opponent, you create a 1/1 black and green Pest creature token with "When this token
//! dies, you gain 1 life."
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Eccentric Pestfinder // Turn Stones
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::EccentricPestfinderTurnStones,
    PrintedShape::EccentricPestfinder,
    &[
        Printed::EccentricPestfinder
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
                    .only_if(&Condition::Compare(
                        Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ))
                    .effect(&Effect::SetPrepared {
                        objects: this(),
                        prepared: true,
                    }),
            ]),
        Printed::TurnStones
            .abilities(&[Ability::spell().effect(&for_each_player(
                each_opponent(),
                &create_tokens(you(), &PEST, 1),
            ))])
            .wordings(&[Wording::of(0).says_you()]),
    ],
)
.creating(&[&PEST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
