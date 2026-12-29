// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Forces {6}{B}{B}
//! Sorcery
//!
//! Destroy all creatures target opponent controls. Draw a card for each creature destroyed this
//! way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmingForces
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            destroy(permanents_controlled_by(
                &target_player(),
                Filter::Types(Types::CREATURE),
            )),
            Effect::Draw {
                player: you(),
                count: Amount::DestroyedThisWay,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
