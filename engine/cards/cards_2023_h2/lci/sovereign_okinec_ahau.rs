// Generated from the card store by `just card header`: notes go below the end marker.
//! Sovereign Okinec Ahau {2}{G}{W}
//! Legendary Creature — Cat Noble, 3/4
//!
//! Ward {2}
//! Whenever Sovereign Okinec Ahau attacks, for each creature you control with power greater than
//! that creature's base power, put a number of +1/+1 counters on that creature equal to the
//! difference.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Each creature's power less its base power, of which the ability puts that many counters.
const DIFFERENCE: Amount = Amount::OfEach(&Amount::Difference(
    &Amount::Power(Objects::Each),
    &Amount::BasePower(Objects::Each),
));

pub static CARD: CardDef = Printed::SovereignOkinecAhau
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        whenever_attacks(&Effect::AddCounters {
            objects: permanents(Filter::All(&[creature(), yours(), power_above_base()])),
            kind: CounterKind::PlusOne,
            count: DIFFERENCE,
        }),
    ])
    .card();
