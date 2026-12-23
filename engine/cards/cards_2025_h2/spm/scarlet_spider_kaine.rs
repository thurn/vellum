// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarlet Spider, Kaine {B}{R}
//! Legendary Creature — Spider Human Hero, 2/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When Scarlet Spider enters, you may discard a card. If you do, put a +1/+1 counter on him.
//! Mayhem {B/R} (You may cast this card from your graveyard for {B/R} if you discarded it this
//! turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarletSpiderKaine
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(
            Condition::Did,
            &add_counters(this(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{B/R}"))])
    .card();
