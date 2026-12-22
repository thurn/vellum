// Generated from the card store by `just card header`: notes go below the end marker.
//! Femeref Archers {2}{G}
//! Creature — Human Archer, 2/2
//!
//! {T}: This creature deals 4 damage to target attacking creature with flying.
// End of the generated card header.
// Phase draft a0478697e608: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FemerefArchers
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();
