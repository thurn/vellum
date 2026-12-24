// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Strike {B}
//! Instant
//!
//! Target creature gets +1/+0 and gains infect until end of turn. (It deals damage to creatures in
//! the form of -1/-1 counters and to players in the form of poison counters.)
// End of the generated card header.
// Provisional (unread 691fa9ec5316, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaintedStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INFECT),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
