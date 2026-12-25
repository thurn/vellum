// Generated from the card store by `just card header`: notes go below the end marker.
//! Splinter, Hamato Yoshi {1}{B}
//! Legendary Creature — Mutant Ninja Rat, 1/3
//!
//! Sneak {B} (You may cast this spell for {B} if you also return an unblocked attacker you control
//! to hand during the declare blockers step. He enters tapped and attacking.)
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Other Ninjas you control get +1/+1.
// End of the generated card header.
// Provisional (unread 20253d9c18d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplinterHamatoYoshi
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Ninja),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{B}"))])
    .card();
