// Generated from the card store by `just card header`: notes go below the end marker.
//! Distinguished Conjurer {1}{W}
//! Creature — Human Wizard, 1/2
//!
//! Whenever another creature you control enters, you gain 1 life.
//! {4}{W}, {T}: Exile another target creature you control, then return it to the battlefield under
//! its owner's control.
// End of the generated card header.
// Phase draft 0107c990b6a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DistinguishedConjurer
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{4}{W}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: None,
                }),
            ])),
    ])
    .card();
