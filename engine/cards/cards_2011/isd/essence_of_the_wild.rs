// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence of the Wild {3}{G}{G}{G}
//! Creature — Avatar, 6/6
//!
//! Creatures you control enter as a copy of this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Filter = Filter::All(&[creature(), yours()]);

pub static CARD: CardDef = Printed::EssenceOfTheWild
    .abilities(&[Ability::replacing(
        &const { Replacement::enter_as_copies_of_this(&YOURS) },
    )])
    .card();
