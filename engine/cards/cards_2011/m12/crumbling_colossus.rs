// Generated from the card store by `just card header`: notes go below the end marker.
//! Crumbling Colossus {5}
//! Artifact Creature — Golem, 7/4
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! When this creature attacks, sacrifice it at end of combat.
// End of the generated card header.
// Provisional (unread a04e5817b548, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrumblingColossus
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        whenever_attacks(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
