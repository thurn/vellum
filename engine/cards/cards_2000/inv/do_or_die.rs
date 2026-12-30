// Generated from the card store by `just card header`: notes go below the end marker.
//! Do or Die {1}{B}
//! Sorcery
//!
//! Separate all creatures target player controls into two piles. Destroy all creatures in the pile
//! of that player's choice. They can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoOrDie
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            separate_permanents(target_player(), creature()),
            destroy_without_regeneration(those()),
        ]))])
    .card();
