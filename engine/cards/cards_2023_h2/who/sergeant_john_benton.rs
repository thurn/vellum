// Generated from the card store by `just card header`: notes go below the end marker.
//! Sergeant John Benton {1}{G}{W}
//! Legendary Creature — Human Soldier, 2/4
//!
//! Trample, haste
//! Share Intelligence — Whenever Sergeant John Benton deals combat damage to a player, you and that
//! player each draw that many cards.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SergeantJohnBenton
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
            Effect::Draw {
                player: that_player(),
                count: Amount::ThatMany,
            },
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Share Intelligence")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
