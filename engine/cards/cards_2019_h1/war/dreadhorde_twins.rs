// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadhorde Twins {3}{R}
//! Creature — Zombie Jackal Warrior, 2/2
//!
//! When this creature enters, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's
//! also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token
//! first.)
//! Zombie tokens you control have trample.
// End of the generated card header.
// Provisional (unread 6f8fd61c12fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadhordeTwins
    .abilities(&[
        when_enters(&amass(crate::tokens::ZOMBIES, 2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Token,
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
