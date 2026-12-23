// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning, Security Sergeant {2}{R}
//! Legendary Creature — Human Soldier, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever Lightning deals combat damage to a player, exile the top card of your library. You may
//! play that card for as long as you control Lightning.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningSecuritySergeant
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::WhileSource(SourceBound::YOU_CONTROL),
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
