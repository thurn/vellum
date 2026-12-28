// Generated from the card store by `just card header`: notes go below the end marker.
//! Balshan Beguiler {2}{U}
//! Creature — Human Wizard, 1/1
//!
//! Whenever this creature deals combat damage to a player, that player reveals the top two cards of
//! their library. You choose one of those cards and put it into their graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalshanBeguiler
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            reveal(top_of_library(&Players::ThatPlayer, 2)),
            choose_cards_among(you(), those(), 1),
            put_into_graveyard(those()),
        ])),
    ])
    .card();
