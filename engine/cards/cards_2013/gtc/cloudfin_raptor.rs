// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudfin Raptor {U}
//! Creature — Bird Mutant, 0/1
//!
//! Flying
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread 81f805d53c6e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudfinRaptor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::evolve()])
    .card();
