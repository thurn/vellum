// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindictive Warden {2}{B/R}
//! Creature — Human Soldier, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
//! {3}: This creature deals 1 damage to each opponent.
// End of the generated card header.
// Phase draft 94b986cc0bae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VindictiveWarden
    .keywords(Keywords::MENACE)
    .abilities(&[
        firebending(1),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
