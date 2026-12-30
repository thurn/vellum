// Generated from the card store by `just card header`: notes go below the end marker.
//! Guildsworn Prowler {1}{B}
//! Creature — Tiefling Rogue Assassin, 2/1
//!
//! Deathtouch
//! When this creature dies, if it wasn't blocking, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuildswornProwler
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Not(&Condition::WasBlockingAtDeath))
        .effect(&draw(you(), 1))])
    .card();
