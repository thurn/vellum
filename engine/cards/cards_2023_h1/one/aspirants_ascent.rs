// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspirant's Ascent {U}
//! Instant
//!
//! Until end of turn, target creature gets +1/+3 and gains flying and toxic 1. (Players dealt
//! combat damage by that creature also get a poison counter.)
// End of the generated card header.
// Provisional (unread 647b602c8c82, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AspirantsAscent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::toxic(1)])
    .card();
