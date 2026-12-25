// Generated from the card store by `just card header`: notes go below the end marker.
//! Invade the City {1}{U}{R}
//! Sorcery
//!
//! Amass Zombies X, where X is the number of instant and sorcery cards in your graveyard. (Put X
//! +1/+1 counters on an Army you control. It's also a Zombie. If you don't control an Army, create
//! a 0/0 black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (unread 0f1fb6b538fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvadeTheCity
    .abilities(&[Ability::spell().where_x().effect(&Effect::Amass {
        player: you(),
        army: crate::tokens::ZOMBIES,
        count: Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )),
    })])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
