// Generated from the card store by `just card header`: notes go below the end marker.
//! Testament of Faith {W}
//! Enchantment
//!
//! {X}: This enchantment becomes an X/X Wall creature with defender in addition to its other types
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TestamentOfFaith
    .abilities(
        &[Ability::activated(Cost::mana(mana("{X}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::X, &Amount::X),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Wall),
                Modification::AddKeywords(Keywords::DEFENDER),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
