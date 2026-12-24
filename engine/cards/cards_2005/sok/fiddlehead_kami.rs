// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiddlehead Kami {4}{G}
//! Creature — Spirit, 3/3
//!
//! Whenever you cast a Spirit or Arcane spell, regenerate this creature.
// End of the generated card header.
// Provisional (unread 3005c7cd80f6, rulings, ui): `just set debt` says what is left to settle.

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
