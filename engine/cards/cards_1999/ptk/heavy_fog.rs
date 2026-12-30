// Generated from the card store by `just card header`: notes go below the end marker.
//! Heavy Fog {1}{G}
//! Instant
//!
//! Cast this spell only during the declare attackers step and only if you've been attacked this
//! step.
//! Prevent all damage that would be dealt to you this turn by attacking creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKERS: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]);

pub static CARD: CardDef = Printed::HeavyFog
    .cast_only_if(&Condition::All(&[
        during(None, TurnPoint::Step(TurnStep::DeclareAttackers)),
        Condition::BeenAttackedThisStep(Players::You),
    ]))
    .abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Players(Players::You),
        Prevention::AllFromSources,
        Some(&ATTACKERS),
        PreventSide::To,
        false,
    ))])
    .card();
