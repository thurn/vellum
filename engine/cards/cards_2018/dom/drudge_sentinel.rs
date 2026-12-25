// Generated from the card store by `just card header`: notes go below the end marker.
//! Drudge Sentinel {2}{B}
//! Creature — Skeleton Warrior, 2/1
//!
//! {3}: Tap this creature. It gains indestructible until end of turn. (Damage and effects that say
//! "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 767e95adf74a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrudgeSentinel
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}"))).effect(&sequence(&[
            Effect::Tap(this()),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
