// Generated from the card store by `just card header`: notes go below the end marker.
//! Bartered Cow {3}{W}
//! Creature — Ox, 3/3
//!
//! When this creature dies and when you discard this card, create a Food token. (It's an artifact
//! with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static MAKE_FOOD: Effect = create_tokens(you(), &FOOD, 1);

pub static CARD: CardDef = Printed::BarteredCow
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&MAKE_FOOD),
        Ability::triggered(&Trigger::DISCARDED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(&MAKE_FOOD),
    ])
    .card()
    .creating(&[&FOOD]);
