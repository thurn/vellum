// Generated from the card store by `just card header`: notes go below the end marker.
//! Electro's Bolt {2}{R}
//! Sorcery
//!
//! Electro's Bolt deals 4 damage to target creature.
//! Mayhem {1}{R} (You may cast this card from your graveyard for {1}{R} if you discarded it this
//! turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElectrosBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{1}{R}"))])
    .card();
