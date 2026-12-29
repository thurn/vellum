// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Daggers {4}{B}{B}
//! Sorcery
//!
//! Destroy all creatures target opponent controls. You lose 2 life for each creature destroyed this
//! way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfDaggers
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            destroy(permanents_controlled_by(
                &target_player(),
                Filter::Types(Types::CREATURE),
            )),
            Effect::LoseLife {
                player: you(),
                amount: Amount::Times(2, &Amount::DestroyedThisWay),
            },
        ]))])
    .wordings(&[Wording::of(0).says_you_at(&[1]).joined(&[Join::Stop])])
    .card();
