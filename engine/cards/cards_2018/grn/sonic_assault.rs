// Generated from the card store by `just card header`: notes go below the end marker.
//! Sonic Assault {1}{U}{R}
//! Instant
//!
//! Tap target creature. Sonic Assault deals 2 damage to that creature's controller.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Provisional (unread 7fc724cf0efc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SonicAssault
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();
