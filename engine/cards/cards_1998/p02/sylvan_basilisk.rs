// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Basilisk {3}{G}{G}
//! Creature — Basilisk, 2/4
//!
//! Whenever this creature becomes blocked by a creature, destroy that creature.
// End of the generated card header.
// Provisional (unread 293446536ea7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanBasilisk
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&destroy(that_card()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
