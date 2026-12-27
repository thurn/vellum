// Generated from the card store by `just card header`: notes go below the end marker.
//! Balefire Dragon {5}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying
//! Whenever this creature deals combat damage to a player, it deals that much damage to each
//! creature that player controls.
// End of the generated card header.
// Provisional (unread 25f50d9c76bd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalefireDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Types(Types::CREATURE),
            )),
            amount: Amount::Carried,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
