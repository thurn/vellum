// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Typhon {2}{G}{G}
//! Creature — Snake Beast, 4/4
//!
//! Escape—{5}{G}{G}, Exile four other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with three +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 6924dd981953, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousTyphon
    .abilities(&[
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{5}{G}{G}"),
        parts: &[CostPart::exile_other(4, Zone::Graveyard, Filter::Any)],
    }])
    .card();
