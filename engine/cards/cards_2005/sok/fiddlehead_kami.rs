// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiddlehead Kami {4}{G}
//! Creature — Spirit, 3/3
//!
//! Whenever you cast a Spirit or Arcane spell, regenerate this creature.
// End of the generated card header.
// Phase draft 3005c7cd80f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiddleheadKami
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&regenerate(this()))])
    .card();
