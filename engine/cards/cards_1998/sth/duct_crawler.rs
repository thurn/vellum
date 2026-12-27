// Generated from the card store by `just card header`: notes go below the end marker.
//! Duct Crawler {R}
//! Creature — Insect, 1/1
//!
//! {1}{R}: Target creature can't block this creature this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuctCrawler
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &blocked_by(this(), BlockedBy::Matching(&Filter::OneOf(&target()))),
            Duration::EndOfTurn,
        ))])
    .card();
