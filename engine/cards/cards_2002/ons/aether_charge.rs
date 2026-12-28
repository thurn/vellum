// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Charge {4}{R}
//! Enchantment
//!
//! Whenever a Beast you control enters, you may have it deal 4 damage to target opponent or
//! planeswalker.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject};

const BEAST_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Beast),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AetherCharge
    .abilities(&[Ability::triggered(&BEAST_ENTERS)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&may(
            you(),
            &damage_from(
                that_card(),
                &Recipients::target(SpecIx::new(0)),
                Amount::Fixed(4),
            ),
        ))])
    .card();
