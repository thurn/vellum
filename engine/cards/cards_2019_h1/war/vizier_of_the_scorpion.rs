// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizier of the Scorpion {2}{B}
//! Creature — Zombie Wizard, 1/1
//!
//! When this creature enters, amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's
//! also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token
//! first.)
//! Zombie tokens you control have deathtouch.
// End of the generated card header.
// Provisional (unread 7aa24b7dfcd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizierOfTheScorpion
    .abilities(&[
        when_enters(&amass(crate::tokens::ZOMBIES, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Token,
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
