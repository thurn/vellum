// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Conclave
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {1}{U}: This land becomes a 2/1 blue Faerie creature with flying until end of turn. It's still a
//! land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieConclave
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(1)),
                Modification::SetColors(Colors::BLUE),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Faerie),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
