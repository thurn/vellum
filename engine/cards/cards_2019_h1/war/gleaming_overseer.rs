// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleaming Overseer {1}{U}{B}
//! Creature — Zombie Wizard, 1/4
//!
//! When this creature enters, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's
//! also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token
//! first.)
//! Zombie tokens you control have hexproof and menace.
// End of the generated card header.
// Provisional (unread e3f89f830fa0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GleamingOverseer
    .abilities(&[
        when_enters(&amass(crate::tokens::ZOMBIES, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Token,
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::MENACE),
            )],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
