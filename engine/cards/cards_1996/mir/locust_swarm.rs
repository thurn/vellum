// Generated from the card store by `just card header`: notes go below the end marker.
//! Locust Swarm {3}{G}
//! Creature — Insect, 1/1
//!
//! Flying
//! {G}: Regenerate this creature.
//! {G}: Untap this creature. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 606362d4f377, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocustSwarm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this())),
        Ability::activated(Cost::mana(mana("{G}")))
            .once_each_turn()
            .effect(&Effect::Untap(this())),
    ])
    .card();
