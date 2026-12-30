// Generated from the card store by `just card header`: notes go below the end marker.
//! Wasitora, Nekoru Queen {2}{B}{R}{G}
//! Legendary Creature — Cat Dragon, 5/4
//!
//! Flying, trample
//! Whenever Wasitora deals combat damage to a player, that player sacrifices a creature of their
//! choice. If the player can't, you create a 3/3 black, red, and green Cat Dragon creature token
//! with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAT_DRAGON: CardDef = Token::CatDragonToken
    .keywords(Keywords::FLYING)
    .card();

pub static CARD: CardDef = Printed::WasitoraNekoruQueen
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            sacrifice_chosen(that_player(), creature(), 1),
            if_then(
                Condition::Not(&Condition::Did),
                &create_tokens(you(), &CAT_DRAGON, 1),
            ),
        ])),
    ])
    .card()
    .creating(&[&CAT_DRAGON]);
