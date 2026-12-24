// Generated from the card store by `just card header`: notes go below the end marker.
//! Raphael, the Nightwatcher {2}{R}{R}
//! Legendary Creature — Mutant Ninja Turtle, 2/3
//!
//! Sneak {1}{R}{R} (You may cast this spell for {1}{R}{R} if you also return an unblocked attacker
//! you control to hand during the declare blockers step. He enters tapped and attacking.)
//! Attacking creatures you control have double strike.
// End of the generated card header.
// Provisional (unread 965d63edbe2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaphaelTheNightwatcher
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{1}{R}{R}"))])
    .card();
