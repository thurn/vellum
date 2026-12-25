// Generated from the card store by `just card header`: notes go below the end marker.
//! Roil Elemental {3}{U}{U}{U}
//! Creature — Elemental, 3/2
//!
//! Flying
//! Landfall — Whenever a land you control enters, you may gain control of target creature for as
//! long as you control this creature.
// End of the generated card header.
// Provisional (unread 1648a5d59614, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RoilElemental
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            ),
        ))])
    .card();
