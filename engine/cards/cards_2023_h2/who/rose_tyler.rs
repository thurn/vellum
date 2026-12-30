// Generated from the card store by `just card header`: notes go below the end marker.
//! Rose Tyler {1}{W}
//! Legendary Creature — Human, 2/2
//!
//! Rose Tyler gets +1/+1 for each time counter on it.
//! Bad Wolf — Whenever Rose Tyler attacks, put a time counter on it for each suspended card you own
//! and each other permanent you control with a time counter on it.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each suspended card you own and each other permanent you control with a time counter on it".
const TIMED: Objects = Objects::And(
    &Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[Filter::Suspended, Filter::Owned(&Players::You)]),
    },
    &Objects::Other(&permanents(Filter::All(&[
        Filter::Whose(&Players::You),
        with_counter(CounterKind::Time),
    ]))),
);

pub static CARD: CardDef = Printed::RoseTyler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Time),
                &Amount::Counters(Objects::This, CounterKind::Time),
                PtSigns::Plus,
            )],
        }),
        whenever_attacks(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::Time,
            count: Amount::Count(&TIMED),
        }),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(1, "Bad Wolf")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
