// Generated from the card store by `just card header`: notes go below the end marker.
//! Decree of Savagery {7}{G}{G}
//! Instant
//!
//! Put four +1/+1 counters on each creature you control.
//! Cycling {4}{G}{G} ({4}{G}{G}, Discard this card: Draw a card.)
//! When you cycle this card, you may put four +1/+1 counters on target creature.
// End of the generated card header.
// Provisional (unread d1b4b163803d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecreeOfSavagery
    .abilities(&[
        Ability::spell().effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            4,
        )),
        Ability::cycling(mana("{4}{G}{G}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &add_counters(target(), CounterKind::PlusOne, 4),
            )),
    ])
    .card();
