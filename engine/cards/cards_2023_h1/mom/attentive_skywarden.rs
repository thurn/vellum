// Generated from the card store by `just card header`: notes go below the end marker.
//! Attentive Skywarden {2}{W}
//! Creature — Phyrexian Kor, 2/2
//!
//! Flying
//! Whenever this creature deals combat damage to a player or battle, transform up to one target
//! Incubator token you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AttentiveSkywarden
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Incubator), Filter::Token, yours()]),
            ))
            .effect(&transform(target())),
    ])
    .card();
