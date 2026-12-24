// Generated from the card store by `just card header`: notes go below the end marker.
//! Radioactive Man {4}{B}
//! Legendary Creature — Human Scientist Villain, 3/5
//!
//! Deathtouch
//! Whenever Radioactive Man deals combat damage to a player, that player loses half their life,
//! rounded up.
// End of the generated card header.
// Provisional (unread d4096c68cabb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadioactiveMan
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Half {
                of: &Amount::Life(that_player()),
                round_up: true,
            },
        }),
    ])
    .card();
