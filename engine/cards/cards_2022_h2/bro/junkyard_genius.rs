// Generated from the card store by `just card header`: notes go below the end marker.
//! Junkyard Genius {1}{B}{R}
//! Creature — Human Artificer, 2/2
//!
//! When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add
//! {C}. This mana can't be spent to cast a nonartifact spell.")
//! {1}{B}{R}, Sacrifice another creature or artifact: Until end of turn, other creatures you
//! control get +1/+0 and gain menace and haste.
// End of the generated card header.
// Provisional (unread 443b2e510027, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::JunkyardGenius
    .abilities(&[
        when_enters(&create_tapped_tokens(you(), &POWERSTONE, 1)),
        Ability::activated(Cost::of(
            mana("{1}{B}{R}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ]))],
        ))
        .effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE.union(Keywords::HASTE)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&POWERSTONE]);
