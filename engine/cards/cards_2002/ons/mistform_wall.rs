// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Wall {2}{U}
//! Creature — Illusion Wall, 1/4
//!
//! This creature has defender as long as it's a Wall.
//! {1}: This creature becomes the creature type of your choice until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistformWall
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(Objects::This, Filter::Subtype(Subtype::Wall))),
            modifications: &[Modification::AddKeywords(Keywords::DEFENDER)],
        }),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::The(ReferenceNoun::Creature))])])
    .card();
