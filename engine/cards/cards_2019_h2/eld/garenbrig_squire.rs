// Generated from the card store by `just card header`: notes go below the end marker.
//! Garenbrig Squire {1}{G}
//! Creature — Human Soldier, 2/2
//!
//! Whenever you cast a creature spell that has an Adventure, this creature gets +1/+1 until end of
//! turn. (It doesn't need to have gone on the adventure first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ADVENTURE_CREATURE_SPELL: Filter =
    Filter::All(&[creature(), Filter::HasAdventure]);

pub static CARD: CardDef = Printed::GarenbrigSquire
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, ADVENTURE_CREATURE_SPELL) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
