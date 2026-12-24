// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Xerex {2}{W}{U}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, return up to one target creature to its owner's hand.
//!
//! Vertex Paladin
//! Creature — Angel Knight, */*
//!
//! Flying
//! Vertex Paladin's power and toughness are each equal to the number of creatures you control.
// End of the generated card header.
// Provisional (unread 5fd63aabaf52, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfXerex,
    PrintedShape::InvasionOfXerex,
    &[
        Printed::InvasionOfXerex.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&return_to_hand(target())),
        ]),
        Printed::VertexPaladin
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[pt_are(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
            })]),
    ],
);
