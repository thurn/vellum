// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghirapur Guide {2}{G}
//! Creature — Elf Scout, 3/2
//!
//! {2}{G}: Target creature you control can't be blocked by creatures with power 2 or less this
//! turn.
// End of the generated card header.
// Provisional (unread a8bae014fbd6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhirapurGuide
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&change_rule(
            &blocked_by(target(), BlockedBy::Matching(&power_at_most(2))),
            Duration::EndOfTurn,
        ))])
    .card();
