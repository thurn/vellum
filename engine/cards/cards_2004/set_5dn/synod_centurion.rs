// Generated from the card store by `just card header`: notes go below the end marker.
//! Synod Centurion {4}
//! Artifact Creature — Construct, 4/4
//!
//! When you control no other artifacts, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 245ec2eec30f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynodCenturion
    .abilities(&[Ability::triggered(&Trigger::state(&Condition::Compare(
        Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            yours(),
        ])))),
        Comparison::Equal,
        Amount::Fixed(0),
    )))
    .effect(&sacrifice(this()))])
    .card();
