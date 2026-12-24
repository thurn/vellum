// Generated from the card store by `just card header`: notes go below the end marker.
//! Loathsome Chimera {2}{G}
//! Creature — Chimera, 4/1
//!
//! Escape—{4}{G}, Exile three other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread d94adb8500f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoathsomeChimera
    .abilities(&[
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{4}{G}"),
        parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
    }])
    .card();
