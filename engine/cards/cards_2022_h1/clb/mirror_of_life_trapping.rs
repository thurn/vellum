// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror of Life Trapping {4}
//! Artifact
//!
//! Whenever a creature enters, if it was cast, exile it, then return all other permanent cards
//! exiled with this artifact to the battlefield under their owners' control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "All other permanent cards exiled with this artifact": all but the creature just exiled.
const OTHERS: Objects = Objects::Matching(
    &Objects::ExceptThose(&Objects::ExiledWithThis),
    Filter::Types(Types::PERMANENT),
);

/// "If it was cast", by any player: also one whose controller took the spell from its caster.
const WAS_CAST: Condition = Condition::Not(&Condition::EnteredUncast);

pub static CARD: CardDef = Printed::MirrorOfLifeTrapping
    .abilities(&[
        Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::A(creature())))
            .only_if(&WAS_CAST)
            .effect(&sequence(&[
                exile_linked(Objects::TriggeredOn),
                return_to_battlefield(OTHERS),
            ])),
    ])
    .card();
