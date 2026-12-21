// Generated from the card store by `just card header`: notes go below the end marker.
//! Indrik Stomphowler {4}{G}
//! Creature — Beast, 4/4
//!
//! When this creature enters, destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft 664065cbdf63: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndrikStomphowler
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
