// Generated from the card store by `just card header`: notes go below the end marker.
//! Mizzium Tank {1}{R}{R}
//! Artifact — Vehicle, 3/2
//!
//! Trample
//! Whenever you cast a noncreature spell, this Vehicle becomes an artifact creature and gets +1/+1
//! until end of turn.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread b9478471450f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MizziumTank
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::ModifyPt(1, 1),
            ],
            Duration::EndOfTurn,
        )),
        Ability::crew(1),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
