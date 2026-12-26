// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgewall Innkeeper {G}
//! Creature — Human Peasant, 1/1
//!
//! Whenever you cast a creature spell that has an Adventure, draw a card. (It doesn't need to have
//! gone on the adventure first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ADVENTURE_CREATURE_SPELL: Filter =
    Filter::All(&[creature(), Filter::HasAdventure]);

pub static CARD: CardDef = Printed::EdgewallInnkeeper
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, ADVENTURE_CREATURE_SPELL) },
    )
    .effect(&draw(you(), 1))])
    .card();
