// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounty Agent {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Vigilance
//! {T}, Sacrifice this creature: Destroy target legendary permanent that's an artifact, creature,
//! or enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BountyAgent
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();

