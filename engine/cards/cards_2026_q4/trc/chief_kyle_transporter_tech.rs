// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief Kyle, Transporter Tech {2}{W}{U}
//! Legendary Creature — Human Artificer, 3/2
//!
//! Landfall — Whenever a land you control enters, exile up to one other target creature you
//! control. Return that card to the battlefield under its owner's control at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (unread 7aee277fc099, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ChiefKyleTransporterTech
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
