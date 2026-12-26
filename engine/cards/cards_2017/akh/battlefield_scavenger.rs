// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Scavenger {1}{R}
//! Creature — Jackal Rogue, 2/2
//!
//! You may exert this creature as it attacks. (It won't untap during your next untap step.)
//! Whenever you exert a creature, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlefieldScavenger
    .abilities(&[
        Ability::exert(None),
        Ability::triggered(&Trigger::exerts(Players::You)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();
