// Generated from the card store by `just card header`: notes go below the end marker.
//! Indrik Stomphowler {4}{G}
//! Creature — Beast, 4/4
//!
//! When this creature enters, destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 664065cbdf63, rulings, ui): `just set debt` says what is left to settle.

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
