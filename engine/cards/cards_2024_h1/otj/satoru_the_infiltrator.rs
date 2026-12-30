// Generated from the card store by `just card header`: notes go below the end marker.
//! Satoru, the Infiltrator {U}{B}
//! Legendary Creature — Human Ninja Rogue, 2/3
//!
//! Menace
//! Whenever Satoru and/or one or more other nontoken creatures you control enter, if none of them
//! were cast or no mana was spent to cast them, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::SatoruTheInfiltrator
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &Trigger::of(
            TriggerEvent::Enters,
            Subject::ThisOr(Filter::All(&[
                Filter::Not(&Filter::Token),
                creature(),
                yours(),
            ])),
        )
        .batched(),
    )
    .only_if(&Condition::Compare(
        Amount::Paid(PaidAmount::ManaSpentOnEntrants),
        Comparison::Equal,
        Amount::Fixed(0),
    ))
    .effect(&draw(you(), 1))])
    .card();
