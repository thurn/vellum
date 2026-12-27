// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuttling Doom Engine {6}
//! Artifact Creature — Construct, 6/6
//!
//! This creature can't be blocked by creatures with power 2 or less.
//! When this creature dies, it deals 6 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread ebab79aceae5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScuttlingDoomEngine
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(6)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
