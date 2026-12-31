// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of Bone {G}{W}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Search your library for a creature card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AltarOfBone
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Types(Types::CREATURE),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
