// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootborn Defenses {2}{W}
//! Instant
//!
//! Populate. Creatures you control gain indestructible until end of turn. (To populate, create a
//! token that's a copy of a creature token you control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootbornDefenses
    .abilities(&[Ability::spell().effect(&sequence(&[
        populate(),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::RootbornDefenses;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Rootborn Defenses copies a creature token")
            .hand(P0, &[CARD_NAME, Card::CallOfTheConclave])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .interaction(&[Card::CallOfTheConclave])
            .actions(&[
                ME.casts(Card::CallOfTheConclave),
                Resolve,
                ME.casts(CARD_NAME),
                Resolve,
                ME.controls("Centaur Token", 2),
            ])];
}
