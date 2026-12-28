// Generated from the card store by `just card header`: notes go below the end marker.
//! Contaminated Drink {X}{U}{B}
//! Instant
//!
//! Draw X cards, then you get half X rad counters, rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContaminatedDrink
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::X,
        },
        Effect::AddPlayerCounters {
            player: you(),
            kind: CounterKind::Rad,
            count: Amount::Half {
                of: &Amount::X,
                round_up: true,
            },
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).says_you_at(&[1])])
    .card();
