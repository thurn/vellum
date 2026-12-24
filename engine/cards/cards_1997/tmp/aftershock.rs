// Generated from the card store by `just card header`: notes go below the end marker.
//! Aftershock {2}{R}{R}
//! Sorcery
//!
//! Destroy target artifact, creature, or land. Aftershock deals 3 damage to you.
// End of the generated card header.
// Provisional (unread 061d8577167c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aftershock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), deal_damage_to(you(), 3)]))])
    .card();
