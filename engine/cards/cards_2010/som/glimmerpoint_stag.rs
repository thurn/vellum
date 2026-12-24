// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmerpoint Stag {2}{W}{W}
//! Creature — Elk, 3/3
//!
//! Vigilance
//! When this creature enters, exile another target permanent. Return that card to the battlefield
//! under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread a0873e9ff9e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimmerpointStag
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
