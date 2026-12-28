// Generated from the card store by `just card header`: notes go below the end marker.
//! Cut the Tethers {2}{U}{U}
//! Sorcery
//!
//! For each Spirit, return it to its owner's hand unless that player pays {3}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CutTheTethers
    .abilities(&[Ability::spell().effect(&for_each_object(
        permanents(Filter::Subtype(Subtype::Spirit)),
        &unless(
            &return_to_hand(Objects::Each),
            owner_of(Objects::Each),
            Cost::of(mana("{3}"), &[]),
        ),
    ))])
    .card();
