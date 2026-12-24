// Generated from the card store by `just card header`: notes go below the end marker.
//! Radjan Spirit {3}{G}
//! Creature — Spirit, 3/2
//!
//! {T}: Target creature loses flying until end of turn.
// End of the generated card header.
// Provisional (unread 5b126df0580a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadjanSpirit
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::LoseKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
