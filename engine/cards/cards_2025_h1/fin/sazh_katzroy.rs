// Generated from the card store by `just card header`: notes go below the end marker.
//! Sazh Katzroy {3}{G}
//! Legendary Creature — Human Pilot, 3/3
//!
//! When Sazh Katzroy enters, you may search your library for a Bird or basic land card, reveal it,
//! put it into your hand, then shuffle.
//! Whenever Sazh Katzroy attacks, put a +1/+1 counter on target creature, then double the number of
//! +1/+1 counters on that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SazhKatzroy
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Bird),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                ]),
                Found::RevealToHand,
            ),
        )),
        whenever_attacks(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            double_counters(target(), CounterKind::PlusOne),
        ]))
        .target(&TargetSpec::creature()),
    ])
    .card();
