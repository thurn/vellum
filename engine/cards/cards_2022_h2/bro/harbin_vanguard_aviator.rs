// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbin, Vanguard Aviator {W}{U}
//! Legendary Creature — Human Soldier, 3/2
//!
//! Flying
//! Whenever you attack with five or more Soldiers, creatures you control get +1/+1 and gain flying
//! until end of turn.
// End of the generated card header.
// Provisional (unread 279cfb4ce713, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarbinVanguardAviator
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        Filter::Subtype(Subtype::Soldier),
        Declared::at_least(5),
    ))
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FLYING),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
