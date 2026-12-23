// Generated from the card store by `just card header`: notes go below the end marker.
//! Strategic Betrayal {1}{B}
//! Sorcery
//!
//! Target opponent exiles a creature they control and their graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrategicBetrayal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                permanents_controlled_by(&target_player(), creature()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(Objects::And(&those(), &graveyard_of(&target_player()))),
        ]))])
    .card();
