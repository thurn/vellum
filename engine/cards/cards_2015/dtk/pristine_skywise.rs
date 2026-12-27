// Generated from the card store by `just card header`: notes go below the end marker.
//! Pristine Skywise {4}{W}{U}
//! Creature — Dragon, 6/4
//!
//! Flying
//! Whenever you cast a noncreature spell, untap this creature. It gains protection from the color
//! of your choice until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PristineSkywise
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            Effect::Untap(this()),
            modify(
                this(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
