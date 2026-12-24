// Generated from the card store by `just card header`: notes go below the end marker.
//! Marrow Bats {4}{B}
//! Creature — Bat Skeleton, 4/1
//!
//! Flying
//! Pay 4 life: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 478616bd02ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarrowBats
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(4)])).effect(&regenerate(this()))
    ])
    .card();
