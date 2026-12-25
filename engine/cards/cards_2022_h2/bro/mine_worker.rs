// Generated from the card store by `just card header`: notes go below the end marker.
//! Mine Worker {2}
//! Artifact Creature — Assembly-Worker, 2/1
//!
//! {T}: You gain 1 life. If you control creatures named Power Plant Worker and Tower Worker, you
//! gain 3 life instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MineWorker
    .abilities(&[Ability::activated(Cost::TAP).effect(&if_else(
        Condition::All(&[
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Named("Power Plant Worker"),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Named("Tower Worker"),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]),
        &gain_life(you(), 3),
        &gain_life(you(), 1),
    ))])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
