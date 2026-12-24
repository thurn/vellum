// Generated from the card store by `just card header`: notes go below the end marker.
//! Underworld Charger {2}{B}
//! Creature — Nightmare Horse, 3/3
//!
//! This creature can't block.
//! Escape—{4}{B}, Exile three other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with two +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 3dde1af0f426, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnderworldCharger
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{4}{B}"),
        parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
    }])
    .card();
