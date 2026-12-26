// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Cacodemon {7}{B}{B}{B}
//! Creature — Demon, 8/8
//!
//! When this creature enters, if you cast it from your hand, destroy all creatures your opponents
//! control, then tap all other creatures you control.
// End of the generated card header.
// Provisional (unread 2c6a520933e0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadCacodemon
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .effect(&sequence(&[
            destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            Effect::Tap(Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();
