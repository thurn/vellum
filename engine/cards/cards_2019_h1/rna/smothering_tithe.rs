// Generated from the card store by `just card header`: notes go below the end marker.
//! Smothering Tithe {3}{W}
//! Enchantment
//!
//! Whenever an opponent draws a card, that player may pay {2}. If the player doesn't, you create a
//! Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Smothering Tithe
static TREASURE: CardDef = Token::TreasureToken.card();

pub static CARD: CardDef = Printed::SmotheringTithe
    .abilities(&[
        Ability::triggered(&Trigger::draws(Players::EachOpponent)).effect(&sequence(&[
            may_pay(that_player(), ManaCost::generic(2)),
            if_then(
                Condition::Not(&Condition::Did),
                &create_tokens(you(), &TREASURE, 1),
            ),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
