// Generated from the card store by `just card header`: notes go below the end marker.
//! Snare the Skies {G}
//! Instant
//!
//! Target creature gets +1/+1 and gains reach until end of turn. (It can block creatures with
//! flying.)
// End of the generated card header.
// Provisional (unread 937ec468fc1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnareTheSkies
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::REACH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
