// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadshot {3}{R}
//! Sorcery
//!
//! Tap target creature. It deals damage equal to its power to another target creature.
// End of the generated card header.
// Provisional (unread cd4d9a5d4402, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deadshot
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&sequence(&[
            Effect::Tap(target()),
            damage_from(
                nth_target(0),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(nth_target(0)),
            ),
        ]))])
    .card();
