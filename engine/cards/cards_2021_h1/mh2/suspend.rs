// Generated from the card store by `just card header`: notes go below the end marker.
//! Suspend {U}
//! Instant
//!
//! Exile target creature and put two time counters on it. If it doesn't have suspend, it gains
//! suspend. (At the beginning of its owner's upkeep, they remove a time counter. When the last is
//! removed, they may play it without paying its mana cost. If it's a creature, it has haste.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Suspend
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            add_counters(those(), CounterKind::Time, 2),
            Effect::Keyword(&KeywordEffect::GainSuspend(those())),
        ]))])
    .card();
