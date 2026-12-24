// Generated from the card store by `just card header`: notes go below the end marker.
//! Pincer Spider {2}{G}
//! Creature — Spider, 2/3
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! Reach (This creature can block creatures with flying.)
//! If this creature was kicked, it enters with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 5ecaf969d0dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PincerSpider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
