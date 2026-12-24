// Generated from the card store by `just card header`: notes go below the end marker.
//! Brandywine Farmer {2}{G}
//! Creature — Halfling Peasant, 1/1
//!
//! When this creature enters or leaves the battlefield, create a Food token. (It's an artifact with
//! "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 4b6ec3fdd181, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
static JOINED_EFFECT_0: Effect = create_tokens(you(), &FOOD, 1);

pub static CARD: CardDef = Printed::BrandywineFarmer
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&FOOD]);
