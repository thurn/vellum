// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden Argosy {4}
//! Legendary Artifact — Vehicle, 3/6
//!
//! Whenever Golden Argosy attacks, exile each creature that crewed it this turn. Return them to the
//! battlefield tapped under their owner's control at the beginning of the next end step.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

/// "Each creature that crewed it this turn".
const CREW: Objects = permanents(Filter::All(&[
    creature(),
    Filter::CrewedOrSaddledThisThisTurn,
]));

pub static CARD: CardDef = Printed::GoldenArgosy
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .effect(&sequence(&[exile(CREW), delay_with(2, those())])),
        Ability::crew(1),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: None,
                counters: &[],
                changed: &[],
            }),
        ),
    ])
    .card();
