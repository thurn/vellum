// Generated from the card store by `just card header`: notes go below the end marker.
//! Argivian Phalanx {5}{W}
//! Creature — Human Kor Soldier, 4/4
//!
//! Affinity for creatures (This spell costs {1} less to cast for each creature you control.)
//! Vigilance (Attacking doesn't cause this creature to tap.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgivianPhalanx
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::affinity(&RuleChange::costs_less_for_each(
        &Amount::Count(&permanents(creature_you_control())),
    ))])
    .card();
