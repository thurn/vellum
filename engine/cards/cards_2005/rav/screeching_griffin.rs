// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Griffin {3}{W}
//! Creature — Griffin, 2/2
//!
//! Flying
//! {R}: Target creature can't block this creature this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &blocked_by(this(), BlockedBy::Matching(&Filter::OneOf(&target()))),
            Duration::EndOfTurn,
        ))])
    .card();
