// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek's Pathfinder {6}
//! Creature — Eldrazi, 5/5
//!
//! {C}: Target creature can't block this creature this turn. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KozileksPathfinder
    .abilities(&[Ability::activated(Cost::mana(mana("{C}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &blocked_by(this(), BlockedBy::Matching(&Filter::OneOf(&target()))),
            Duration::EndOfTurn,
        ))])
    .card();
