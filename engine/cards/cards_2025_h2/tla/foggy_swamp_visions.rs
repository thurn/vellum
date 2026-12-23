// Generated from the card store by `just card header`: notes go below the end marker.
//! Foggy Swamp Visions {1}{B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, waterbend {X}. (While paying a waterbend cost, you can
//! tap your artifacts and creatures to help. Each one pays for {1}.)
//! Exile X target creature cards from graveyards. For each creature card exiled this way, create a
//! token that's a copy of it. At the beginning of your next end step, sacrifice those tokens.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoggySwampVisions
    .additional_cost(&[CostPart::OneOf(&[Cost::of(
        ManaCost::X,
        &[CostPart::waterbend_x()],
    )])])
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly_x(
                TargetKind::GraveyardCard,
                creature(),
            ))
            .effect(&sequence(&[
                exile(target()),
                create_copy(you(), those()),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
