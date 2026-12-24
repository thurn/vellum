// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm, Shaker of Skies {4}{G}{G}
//! Legendary Creature — Mutant Hero, 4/3
//!
//! Flying
//! When Storm enters, destroy up to one target artifact, enchantment, or creature with flying.
// End of the generated card header.
// Provisional (unread 2b79a0e9e7af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormShakerOfSkies
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
