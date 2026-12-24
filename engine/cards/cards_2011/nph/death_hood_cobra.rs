// Generated from the card store by `just card header`: notes go below the end marker.
//! Death-Hood Cobra {1}{G}
//! Creature — Phyrexian Snake, 2/2
//!
//! {1}{G}: This creature gains reach until end of turn.
//! {1}{G}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread 3a64a0a8be2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathHoodCobra
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::REACH)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
