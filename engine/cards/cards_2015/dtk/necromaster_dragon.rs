// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromaster Dragon {3}{U}{B}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you may pay {2}. If you do, create a 2/2
//! black Zombie creature token and each opponent mills two cards.
// End of the generated card header.
// Provisional (unread 1be022fbdb22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Necromaster Dragon
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::NecromasterDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(
                if_you_do(),
                &sequence(&[create_tokens(you(), &ZOMBIE, 1), mill(each_opponent(), 2)]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card()
    .creating(&[&ZOMBIE]);
