// Generated from the card store by `just card header`: notes go below the end marker.
//! Destructive Revelry {R}{G}
//! Instant
//!
//! Destroy target artifact or enchantment. Destructive Revelry deals 2 damage to that permanent's
//! controller.
// End of the generated card header.
// Provisional (unread 928bea5723a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DestructiveRevelry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .card();
