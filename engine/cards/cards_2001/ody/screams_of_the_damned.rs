// Generated from the card store by `just card header`: notes go below the end marker.
//! Screams of the Damned {3}{B}{B}
//! Enchantment
//!
//! {1}{B}, Exile a card from your graveyard: This enchantment deals 1 damage to each creature and
//! each player.
// End of the generated card header.
// Provisional (unread 44ef551ccab3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreamsOfTheDamned
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::exile(1, Zone::Graveyard, Filter::Any)],
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(1),
    })])
    .card();
