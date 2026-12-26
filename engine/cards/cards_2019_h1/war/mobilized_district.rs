// Generated from the card store by `just card header`: notes go below the end marker.
//! Mobilized District
//! Land
//!
//! {T}: Add {C}.
//! {4}: This land becomes a 3/3 Citizen creature with vigilance until end of turn. It's still a
//! land. This ability costs {1} less to activate for each legendary creature and planeswalker you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MobilizedDistrict
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{4}")))
            .costs_less_by(&Amount::Count(&permanents(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ]))))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Citizen),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
