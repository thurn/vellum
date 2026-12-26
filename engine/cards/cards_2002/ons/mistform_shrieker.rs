// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Shrieker {3}{U}{U}
//! Creature — Illusion, 3/3
//!
//! Flying
//! {1}: This creature becomes the creature type of your choice until end of turn.
//! Morph {3}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 1d485251ee6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistformShrieker
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::EndOfTurn,
        ))],
    )
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Creature))])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{U}{U}")))])
    .card();
