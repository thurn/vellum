// Generated from the card store by `just card header`: notes go below the end marker.
//! Treefolk Mystic {3}{G}
//! Creature — Treefolk, 2/4
//!
//! Whenever this creature blocks or becomes blocked by a creature, destroy all Auras attached to
//! that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreefolkMystic
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&const { creature() }) },
    )
    .effect(&destroy(permanents(Filter::All(&[
        Filter::Subtype(Subtype::Aura),
        Filter::AttachedTo(&Objects::TriggeredOn),
    ]))))])
    .card();
