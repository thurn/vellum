// Generated from the card store by `just card header`: notes go below the end marker.
//! Kotis, the Fangkeeper {1}{B}{G}{U}
//! Legendary Creature — Zombie Warrior, 2/1
//!
//! Indestructible
//! Whenever Kotis deals combat damage to a player, exile the top X cards of their library, where X
//! is the amount of damage dealt. You may cast any number of spells with mana value X or less from
//! among them without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The amount of damage dealt" plus one: a spell "with mana value X or less" has less than that.
const MORE_THAN_THE_DAMAGE: Amount = Amount::Plus(1, &Amount::Carried);

pub static CARD: CardDef = Printed::KotisTheFangkeeper
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library_amount(
                &Players::ThatPlayer,
                &Amount::Carried,
            )),
            may_cast_any_number_free(you(), those(), MORE_THAN_THE_DAMAGE),
        ])),
    ])
    .card();
