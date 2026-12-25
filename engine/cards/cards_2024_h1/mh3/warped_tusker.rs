// Generated from the card store by `just card header`: notes go below the end marker.
//! Warped Tusker {7}
//! Creature — Eldrazi Boar Beast, 6/8
//!
//! Reach
//! When you cast or cycle Warped Tusker, create a 0/1 colorless Eldrazi Spawn creature token with
//! "Sacrifice this token: Add {C}."
//! Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

const CAST_OR_CYCLED: Trigger = Trigger::CAST.also(&Trigger::CYCLED);

pub static CARD: CardDef = Printed::WarpedTusker
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&CAST_OR_CYCLED)
            .in_zones(
                ZoneSet::STACK
                    .union(ZoneSet::GRAVEYARD)
                    .union(ZoneSet::EXILE),
            )
            .effect(&create_tokens(you(), &ELDRAZI_SPAWN, 1)),
        Ability::cycling(mana("{2}{G}")),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
