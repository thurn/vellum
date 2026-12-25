// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnetic Snuffler {5}
//! Artifact Creature — Construct, 4/4
//!
//! When this creature enters, return target Equipment card from your graveyard to the battlefield
//! attached to this creature.
//! Whenever you sacrifice an artifact, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagneticSnuffler
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&put_onto_attached(
                &onto_battlefield(target()),
                &Filter::OneOf(&this()),
            )),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
