// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtus the Veiled {2}{B}
//! Legendary Creature — Azra Assassin, 1/1
//!
//! Partner with Gorm the Great (When this creature enters, target player may put Gorm into their
//! hand from their library, then shuffle.)
//! Deathtouch
//! Whenever Virtus deals combat damage to a player, that player loses half their life, rounded up.
// End of the generated card header.
// Provisional (unread b5299c67ff2a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirtusTheVeiled
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Gorm the Great")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Gorm the Great"),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Half {
                of: &Amount::Life(that_player()),
                round_up: true,
            },
        }),
    ])
    .card();
