// Generated from the card store by `just card header`: notes go below the end marker.
//! Spin Engine {3}
//! Artifact Creature — Construct, 3/1
//!
//! {R}: Target creature can't block this creature this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinEngine
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &blocked_by(this(), BlockedBy::Matching(&Filter::OneOf(&target()))),
            Duration::EndOfTurn,
        ))])
    .card();
