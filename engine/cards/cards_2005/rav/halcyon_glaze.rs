// Generated from the card store by `just card header`: notes go below the end marker.
//! Halcyon Glaze {1}{U}{U}
//! Enchantment
//!
//! Whenever you cast a creature spell, this enchantment becomes a 4/4 Illusion creature with flying
//! in addition to its other types until end of turn.
// End of the generated card header.
// Provisional (unread 55e5709a2140, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HalcyonGlaze
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtype(Subtype::Illusion),
        ],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
