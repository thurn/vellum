// Generated from the card store by `just card header`: notes go below the end marker.
//! Arms Dealer {2}{R}
//! Creature — Goblin Rogue, 1/1
//!
//! {1}{R}, Sacrifice a Goblin: This creature deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread f203b71b401e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmsDealer
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Goblin))],
    ))
    .target(&TargetSpec::creature())
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(4),
    })])
    .card();
