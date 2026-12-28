// Generated from the card store by `just card header`: notes go below the end marker.
//! Titanbones, Towering Heart {3}{G}
//! Legendary Creature — Skeleton Druid, 4/3
//!
//! Reach
//! Whenever you gain life, put two +1/+1 counters on Titanbones.
//! When you discard this card, you gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitanbonesToweringHeart
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        )),
        Ability::triggered(&Trigger::DISCARDED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
