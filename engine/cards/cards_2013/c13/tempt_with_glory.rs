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
#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEMPT: &str = Card::TemptWithGlory;
    const BEARS: &str = Prop::GreenCreature;
    const BOARD: &[&str] = &[
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        BEARS,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The 2013-10-17 ruling counts the opponents who accepted the offer, whatever they
        // control.
        Scenario::new("an opponent with no creatures who accepts earns another counter")
            .battlefield(P0, BOARD)
            .hand(P0, &[TEMPT])
            .actions(&[
                ME.casts(TEMPT),
                Resolve,
                THEM.yes(),
                ME.counters(BEARS, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("an opponent with no creatures who declines earns no counter")
            .battlefield(P0, BOARD)
            .hand(P0, &[TEMPT])
            .actions(&[
                ME.casts(TEMPT),
                Resolve,
                THEM.no(),
                ME.counters(BEARS, CounterKind::PlusOne, 1),
            ]),
    ];
}
