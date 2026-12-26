// Generated from the card store by `just card header`: notes go below the end marker.
//! Knighted Myr {2}{W}
//! Artifact Creature — Myr Knight, 2/2
//!
//! {2}{W}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
//! Whenever one or more +1/+1 counters are put on this creature, it gains double strike until end
//! of turn.
// End of the generated card header.
// Provisional (unread ed821b5bf8bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightedMyr
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&Effect::Adapt(1)),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
