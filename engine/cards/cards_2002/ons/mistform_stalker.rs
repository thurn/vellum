// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Stalker {1}{U}
//! Creature — Illusion, 1/1
//!
//! {1}: This creature becomes the creature type of your choice until end of turn.
//! {2}{U}{U}: This creature gets +2/+2 and gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 17e73c5e9ed0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistformStalker
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{2}{U}{U}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Creature))])])
    .card();
