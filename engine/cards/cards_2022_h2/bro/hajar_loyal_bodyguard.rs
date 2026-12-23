// Generated from the card store by `just card header`: notes go below the end marker.
//! Hajar, Loyal Bodyguard {R}{G}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Sacrifice Hajar: Legendary creatures you control get +1/+0 and gain indestructible until end of
//! turn.
// End of the generated card header.
// Phase draft 741c95a86375: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HajarLoyalBodyguard
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
