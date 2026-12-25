// Generated from the card store by `just card header`: notes go below the end marker.
//! Scornful Aether-Lich {3}{U}
//! Artifact Creature — Zombie Wizard, 2/4
//!
//! {W}{B}: This creature gains fear and vigilance until end of turn. (Attacking doesn't cause it to
//! tap, and it can't be blocked except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread 98e4ac2534f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScornfulAetherLich
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}{B}"))).effect(&modify(
            this(),
            &[
                Modification::AddKeywords(Keywords::FEAR),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
