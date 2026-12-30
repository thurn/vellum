// Generated from the card store by `just card header`: notes go below the end marker.
//! Embiggen {G}
//! Instant
//!
//! Until end of turn, target non-Brushwagg creature gets +1/+1 for each supertype, card type, and
//! subtype it has.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_BRUSHWAGG: Filter = Filter::All(&[
    creature(),
    Filter::Not(&Filter::Subtype(Subtype::Brushwagg)),
]);

const WORDS: Amount = Amount::TypeWordCount(target());

pub static CARD: CardDef = Printed::Embiggen
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(NON_BRUSHWAGG))
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&WORDS, &WORDS)],
            Duration::EndOfTurn,
        ))])
    .card();
