// Generated from the card store by `just card header`: notes go below the end marker.
//! Femeref Archers {2}{G}
//! Creature — Human Archer, 2/2
//!
//! {T}: This creature deals 4 damage to target attacking creature with flying.
// End of the generated card header.
// Provisional (unread a0478697e608, rulings, ui): `just set debt` says what is left to settle.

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
