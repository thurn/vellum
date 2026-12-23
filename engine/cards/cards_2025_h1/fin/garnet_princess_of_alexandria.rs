// Generated from the card store by `just card header`: notes go below the end marker.
//! Garnet, Princess of Alexandria {G}{W}
//! Legendary Creature — Human Noble Cleric, 2/2
//!
//! Lifelink
//! Whenever Garnet attacks, you may remove a lore counter from each of any number of Sagas you
//! control. Put a +1/+1 counter on Garnet for each lore counter removed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Any number of Sagas you control": one with no lore counter gives none.
static YOUR_SAGAS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Saga),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::GarnetPrincessOfAlexandria
    .keywords(Keywords::LIFELINK)
    .abilities(&[whenever_attacks(&sequence(&[
        choose_any_number(
            you(),
            YOUR_SAGAS,
            Prompt::remove_counter_each(CounterKind::Lore),
        ),
        remove_counters(those(), CounterKind::Lore, 1),
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::ThatMany,
        },
    ]))])
    .card();
