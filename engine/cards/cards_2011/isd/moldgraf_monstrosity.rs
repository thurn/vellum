// Generated from the card store by `just card header`: notes go below the end marker.
//! Moldgraf Monstrosity {4}{G}{G}{G}
//! Creature — Insect, 8/8
//!
//! Trample
//! When this creature dies, exile it, then return two creature cards at random from your graveyard
//! to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoldgrafMonstrosity
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        exile(Objects::TriggeredOnIn(Zone::Graveyard)),
        sequence(&[
            choose_random_up_to(
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                Amount::Fixed(2),
            ),
            return_to_battlefield(those()),
        ]),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
