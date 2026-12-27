// Generated from the card store by `just card header`: notes go below the end marker.
//! Hell's Thunder {1}{R}{R}
//! Creature — Elemental, 4/4
//!
//! Flying, haste
//! At the beginning of the end step, sacrifice this creature.
//! Unearth {4}{R} ({4}{R}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 426eb45cf345, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellsThunder
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
        Ability::unearth(mana("{4}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
