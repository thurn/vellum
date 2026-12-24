// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghastly Gloomhunter {1}{B}
//! Creature — Zombie Bat, 1/1
//!
//! Kicker {3}{B} (You may pay an additional {3}{B} as you cast this spell.)
//! Flying, lifelink
//! If this creature was kicked, it enters with two +1/+1 counters on it.
// End of the generated card header.
// Phase draft 7364dd5dec60: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhastlyGloomhunter
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
