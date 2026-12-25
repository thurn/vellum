// Generated from the card store by `just card header`: notes go below the end marker.
//! Tiller of Flesh {3}{W}
//! Creature — Phyrexian Knight, 2/4
//!
//! Whenever you cast a spell that targets one or more permanents, incubate 2. (Create an Incubator
//! token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0
//! Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TillerOfFlesh
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Targets {
            what: &Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Any,
            }),
            only: false,
        },
    ))
    .effect(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2))))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
