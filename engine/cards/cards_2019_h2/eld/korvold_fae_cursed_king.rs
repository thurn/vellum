// Generated from the card store by `just card header`: notes go below the end marker.
//! Korvold, Fae-Cursed King {2}{B}{R}{G}
//! Legendary Creature — Dragon Noble, 4/4
//!
//! Flying
//! Whenever Korvold enters or attacks, sacrifice another permanent.
//! Whenever you sacrifice a permanent, put a +1/+1 counter on Korvold and draw a card.
// End of the generated card header.
// Provisional (unread 8fe9ecfbeff0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sacrifice_another(you(), Filter::Any);

pub static CARD: CardDef = Printed::KorvoldFaeCursedKing
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Any)) },
        )
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card();
