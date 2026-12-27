// Generated from the card store by `just card header`: notes go below the end marker.
//! Stirring Wildwood
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
//! {1}{G}{W}: Until end of turn, this land becomes a 3/4 green and white Elemental creature with
//! reach. It's still a land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StirringWildwood
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{1}{G}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(4)),
                Modification::SetColors(Colors::GREEN.union(Colors::WHITE)),
                Modification::AddKeywords(Keywords::REACH),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Elemental),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
