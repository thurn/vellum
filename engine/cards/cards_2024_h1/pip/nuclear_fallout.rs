// Generated from the card store by `just card header`: notes go below the end marker.
//! Nuclear Fallout {X}{B}{B}
//! Sorcery
//!
//! Each creature gets twice -X/-X until end of turn. Each player gets X rad counters.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Twice -X".
const TWICE_X: Amount = Amount::Times(2, &Amount::X);

pub static CARD: CardDef = Printed::NuclearFallout
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::minus_pt_by(&TWICE_X, &TWICE_X)],
            Duration::EndOfTurn,
        ),
        Effect::AddPlayerCounters {
            player: each_player(),
            kind: CounterKind::Rad,
            count: Amount::X,
        },
    ]))])
    .card();
