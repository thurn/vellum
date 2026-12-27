// Generated from the card store by `just card header`: notes go below the end marker.
//! Tar Fiend {5}{B}
//! Creature — Elemental, 4/4
//!
//! Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! twice that many +1/+1 counters on it.)
//! When this creature enters, target player discards a card for each creature it devoured.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TarFiend
    .abilities(&[
        Ability::devour(2),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&Effect::Discard {
                player: target_player(),
                count: Amount::Devoured(Objects::This),
            }),
    ])
    .card();
