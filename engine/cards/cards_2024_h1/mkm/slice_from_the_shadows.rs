// Generated from the card store by `just card header`: notes go below the end marker.
//! Slice from the Shadows {X}{B}
//! Instant
//!
//! This spell can't be countered. (This includes by the ward ability.)
//! Target creature gets -X/-X until end of turn.
// End of the generated card header.
// Provisional (unread 5f4f9c6af48d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SliceFromTheShadows
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
