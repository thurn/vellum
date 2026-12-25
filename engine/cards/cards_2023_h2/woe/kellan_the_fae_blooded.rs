// Generated from the card store by `just card header`: notes go below the end marker.
//! Kellan, the Fae-Blooded {2}{R}
//! Legendary Creature — Human Faerie, 2/2
//!
//! Double strike
//! Other creatures you control get +1/+0 for each Aura and Equipment attached to Kellan.
//!
//! Birthright Boon {1}{W}
//! Sorcery — Adventure
//!
//! Search your library for an Aura or Equipment card, reveal it, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 25382d389daf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KellanTheFaeBlooded,
    PrintedShape::KellanTheFaeBlooded,
    &[
        Printed::KellanTheFaeBlooded
            .keywords(Keywords::DOUBLE_STRIKE)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                condition: None,
                modifications: &[Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::Subtype(Subtype::Equipment),
                        ]),
                        Filter::AttachedTo(&Objects::This),
                    ]))),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                )],
            })]),
        Printed::BirthrightBoon.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ]),
            Found::RevealToHand,
        ))]),
    ],
);
