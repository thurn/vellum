// Generated from the card store by `just card header`: notes go below the end marker.
//! Penumbra Kavu {4}{G}
//! Creature — Kavu, 3/3
//!
//! When this creature dies, create a 3/3 black Kavu creature token.
// End of the generated card header.
// Provisional (unread 8dfac38c66e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static KAVU: CardDef = unprinted_token(
    "Kavu Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Kavu]),
    Colors::BLACK,
    Some((3, 3)),
)
.card();

pub static CARD: CardDef = Printed::PenumbraKavu
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &KAVU, 1))])
    .card()
    .creating(&[&KAVU]);
