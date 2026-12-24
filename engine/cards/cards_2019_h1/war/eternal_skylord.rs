// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Skylord {4}{U}
//! Creature — Zombie Wizard, 3/3
//!
//! When this creature enters, amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's
//! also a Zombie. If you don't control an Army, create a 0/0 black Zombie Army creature token
//! first.)
//! Zombie tokens you control have flying.
// End of the generated card header.
// Provisional (unread c14f7e22fe29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternalSkylord
    .abilities(&[
        when_enters(&amass(crate::tokens::ZOMBIES, 2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Token,
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
