// Generated from the card store by `just card header`: notes go below the end marker.
//! Angrath, Captain of Chaos {2}{B/R}{B/R}
//! Legendary Planeswalker — Angrath, loyalty 5
//!
//! Creatures you control have menace.
//! −2: Amass Zombies 2. (Put two +1/+1 counters on an Army you control. It's also a Zombie. If you
//! don't control an Army, create a 0/0 black Zombie Army creature token first.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngrathCaptainOfChaos
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::activated(Cost::loyalty(-2)).effect(&amass(crate::tokens::ZOMBIES, 2)),
    ])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
