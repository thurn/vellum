// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Sliver {1}{U}
//! Creature — Illusion Sliver, 1/1
//!
//! All Slivers have "{1}: This permanent becomes the creature type of your choice in addition to
//! its other types until end of turn."
// End of the generated card header.
// Provisional (unread 23503464a83a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistformSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::The(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .grants(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
            Duration::EndOfTurn,
        ))],
    )
    .card();
