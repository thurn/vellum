// Generated from the card store by `just card header`: notes go below the end marker.
//! Drownyard Lurker {7}
//! Creature — Eldrazi Trilobite, 7/7
//!
//! Vigilance
//! When you cast or cycle Drownyard Lurker, create a 0/1 colorless Eldrazi Spawn creature token
//! with "Sacrifice this token: Add {C}."
//! Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

const CAST_OR_CYCLED: Trigger = Trigger::CAST.also(&Trigger::CYCLED);

pub static CARD: CardDef = Printed::DrownyardLurker
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&CAST_OR_CYCLED)
            .in_zones(
                ZoneSet::STACK
                    .union(ZoneSet::GRAVEYARD)
                    .union(ZoneSet::EXILE),
            )
            .effect(&create_tokens(you(), &ELDRAZI_SPAWN, 1)),
        Ability::cycling(mana("{2}{U}")),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
