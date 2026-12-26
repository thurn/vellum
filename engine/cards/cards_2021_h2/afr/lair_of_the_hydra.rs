// Generated from the card store by `just card header`: notes go below the end marker.
//! Lair of the Hydra
//! Land
//!
//! If you control two or more other lands, this land enters tapped.
//! {T}: Add {G}.
//! {X}{G}: Until end of turn, this land becomes an X/X green Hydra creature. It's still a land. X
//! can't be 0.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LairOfTheHydra
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::mana(mana("{X}{G}")))
            .x_not_zero()
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::X, &Amount::X),
                    Modification::SetColors(Colors::GREEN),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Hydra),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
