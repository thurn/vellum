// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of Storm Giants
//! Land
//!
//! If you control two or more other lands, this land enters tapped.
//! {T}: Add {U}.
//! {5}{U}: Until end of turn, this land becomes a 7/7 blue Giant creature with ward {3}. It's still
//! a land. (Whenever it becomes the target of a spell or ability an opponent controls, counter it
//! unless that player pays {3}.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallOfStormGiants
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::mana(mana("{5}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(7)),
                Modification::SetColors(Colors::BLUE),
                Modification::grant(0),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Giant),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .grants(&[Ability::ward(Cost::mana(mana("{3}")))])
    .card();
