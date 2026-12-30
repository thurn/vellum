// Generated from the card store by `just card header`: notes go below the end marker.
//! The Prima Vista {4}{U}
//! Legendary Artifact — Vehicle, 5/3
//!
//! Flying
//! Whenever you cast a noncreature spell, if at least four mana was spent to cast it, The Prima
//! Vista becomes an artifact creature until end of turn.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_MANA: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::ThePrimaVista
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .only_if(&FOUR_MANA)
            .effect(&modify(
                this(),
                &[Modification::AddTypes(
                    Types::ARTIFACT.union(Types::CREATURE),
                )],
                Duration::EndOfTurn,
            )),
        Ability::crew(2),
    ])
    .card();
