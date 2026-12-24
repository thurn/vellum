// Generated from the card store by `just card header`: notes go below the end marker.
//! Telim'Tor's Darts {2}
//! Artifact
//!
//! {2}, {T}: This artifact deals 1 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 8ad054afbffd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelimtorsDarts
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1))],
    )
    .card();
