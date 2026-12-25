// Generated from the card store by `just card header`: notes go below the end marker.
//! Poison the Well {2}{B/R}{B/R}
//! Sorcery
//!
//! Destroy target land. Poison the Well deals 2 damage to that land's controller.
// End of the generated card header.
// Provisional (unread 156c96caf442, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisonTheWell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .card();
