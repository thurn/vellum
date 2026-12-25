// Generated from the card store by `just card header`: notes go below the end marker.
//! Warstorm Surge {5}{R}
//! Enchantment
//!
//! Whenever a creature you control enters, it deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread 9064d672b28e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WarstormSurge
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&damage_from(
            that_card(),
            &Recipients::target(SpecIx::new(0)),
            Amount::Power(that_card()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
