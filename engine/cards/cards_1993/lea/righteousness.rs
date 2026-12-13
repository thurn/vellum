// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteousness {W}
//! Instant
//!
//! Target blocking creature gets +7/+7 until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Righteousness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Blocking,
        ])))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(7, 7)],
            Duration::EndOfTurn,
        ))])
    .card();
