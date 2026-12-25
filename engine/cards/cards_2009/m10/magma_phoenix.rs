// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Phoenix {3}{R}{R}
//! Creature — Phoenix, 3/3
//!
//! Flying
//! When this creature dies, it deals 3 damage to each creature and each player.
//! {3}{R}{R}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d4cb3a38b15d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(3),
        }),
        Ability::activated(Cost::mana(mana("{3}{R}{R}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
