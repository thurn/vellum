// Generated from the card store by `just card header`: notes go below the end marker.
//! Civic Gardener {1}{G}
//! Creature — Human Citizen, 2/2
//!
//! Whenever this creature attacks, untap target creature or land.
// End of the generated card header.
// Provisional (unread e40c2687a8c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CivicGardener
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
