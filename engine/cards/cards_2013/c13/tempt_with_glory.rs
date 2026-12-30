// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempt with Glory {5}{W}
//! Sorcery
//!
//! Tempting offer — Put a +1/+1 counter on each creature you control. Each opponent may put a +1/+1
//! counter on each creature they control. For each opponent who does, put a +1/+1 counter on each
//! creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Put a +1/+1 counter on each creature you control."
const ON_YOURS: Effect = add_counters(
    permanents(Filter::All(&[creature(), yours()])),
    CounterKind::PlusOne,
    1,
);

pub static CARD: CardDef = Printed::TemptWithGlory
    .abilities(&[Ability::spell().effect(&sequence(&[
        ON_YOURS,
        offer_each(
            each_opponent(),
            &add_counters(
                cards_in(Zone::Battlefield, &Players::ThatPlayer, creature()),
                CounterKind::PlusOne,
                1,
            ),
            &ON_YOURS,
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Tempting offer")])
    .card();
