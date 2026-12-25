// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprouting Vines {2}{G}
//! Instant
//!
//! Search your library for a basic land card, reveal that card, put it into your hand, then
//! shuffle.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (unread 085542b3a506, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SproutingVines
    .abilities(&[
        Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::storm(),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
