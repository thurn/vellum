// Generated from the card store by `just card header`: notes go below the end marker.
//! Chomping Changeling {2}{G}
//! Creature — Shapeshifter, 1/2
//!
//! Changeling (This card is every creature type.)
//! When this creature enters, destroy up to one target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 306b12bfc009, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChompingChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
