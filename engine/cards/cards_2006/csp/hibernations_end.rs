// Generated from the card store by `just card header`: notes go below the end marker.
//! Hibernation's End {4}{G}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Whenever you pay this enchantment's cumulative upkeep, you may search your library for a
//! creature card with mana value equal to the number of age counters on this enchantment, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PAID: Trigger = Trigger::of(
    TriggerEvent::CumulativeUpkeepPaid,
    vellum_card::Subject::This,
)
.whose(you());
static AGE_COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::Age);
static CREATURE_OF_MV: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(
        Stat::ManaValue,
        Comparison::Equal,
        StatValue::Amount(&AGE_COUNTERS),
    ),
]);
static SEARCH: Effect = may(
    you(),
    &search(you(), CREATURE_OF_MV, Found::OntoBattlefield),
);

pub static CARD: CardDef = Printed::HibernationsEnd
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::triggered(&PAID).effect(&SEARCH),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
