// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfsbane, Highland Hero {1}{G}
//! Legendary Creature — Mutant Werewolf Hero, 2/2
//!
//! Trample (This creature can deal excess combat damage to the player she's attacking.)
//! {2}{G}: Wolfsbane gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread fc0b5601b904, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolfsbaneHighlandHero
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
