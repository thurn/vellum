// Generated from the card store by `just card header`: notes go below the end marker.
//! Cave of the Frost Dragon
//! Land
//!
//! If you control two or more other lands, this land enters tapped.
//! {T}: Add {W}.
//! {4}{W}: This land becomes a 3/4 white Dragon creature with flying until end of turn. It's still
//! a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaveOfTheFrostDragon
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(4)),
                Modification::SetColors(Colors::WHITE),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Dragon),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
