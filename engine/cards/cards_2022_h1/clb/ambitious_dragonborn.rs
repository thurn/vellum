// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambitious Dragonborn {3}{G}
//! Creature — Dragon Barbarian, 0/0
//!
//! This creature enters with X +1/+1 counters on it, where X is the greatest power among creatures
//! you control and creature cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES_AND_CREATURE_CARDS: Objects = Objects::And(
    &permanents(creature_you_control()),
    &cards_in(Zone::Graveyard, &Players::You, creature()),
);

pub static CARD: CardDef = Printed::AmbitiousDragonborn
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Greatest(Stat::Power, &YOUR_CREATURES_AND_CREATURE_CARDS),
    ))])
    .card();
