// Generated from the card store by `just card header`: notes go below the end marker.
//! Jennika's Technique {2}{R}
//! Instant
//!
//! Sneak {R} (You may cast this spell for {R} if you also return an unblocked attacker you control
//! to hand during the declare blockers step.)
//! Jennika's Technique deals 2 damage to each creature.
// End of the generated card header.
// Provisional (unread 650d1c7fdd9f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JennikasTechnique
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(2),
    })])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{R}"))])
    .card();
