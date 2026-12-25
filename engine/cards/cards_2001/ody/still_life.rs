// Generated from the card store by `just card header`: notes go below the end marker.
//! Still Life {1}{G}{G}
//! Enchantment
//!
//! {G}{G}: This enchantment becomes a 4/3 Centaur creature in addition to its other types until end
//! of turn.
// End of the generated card header.
// Provisional (unread 1d31b9c6cdd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StillLife
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Centaur),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
