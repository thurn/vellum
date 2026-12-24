// Generated from the card store by `just card header`: notes go below the end marker.
//! Certain Death {5}{B}
//! Sorcery
//!
//! Destroy target creature. Its controller loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 79afe77cb863, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CertainDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 2),
            gain_life(you(), 2),
        ]))])
    .card();
