// Generated from the card store by `just card header`: notes go below the end marker.
//! Jennika's Technique {2}{R}
//! Instant
//!
//! Sneak {R} (You may cast this spell for {R} if you also return an unblocked attacker you control
//! to hand during the declare blockers step.)
//! Jennika's Technique deals 2 damage to each creature.
// End of the generated card header.
// Phase draft 650d1c7fdd9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JennikasTechnique
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(2),
    })])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{R}"))])
    .card();
