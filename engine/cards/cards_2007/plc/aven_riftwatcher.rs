// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Riftwatcher {2}{W}
//! Creature — Bird Rebel Soldier, 2/3
//!
//! Flying
//! Vanishing 3 (This creature enters with three time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! When this creature enters or leaves the battlefield, you gain 2 life.
// End of the generated card header.
// Phase draft 43dc32214db3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = gain_life(you(), 2);

pub static CARD: CardDef = Printed::AvenRiftwatcher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
