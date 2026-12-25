// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheriff of Safe Passage {2}{W}
//! Creature — Human Knight, 0/0
//!
//! This creature enters with a +1/+1 counter on it plus an additional +1/+1 counter on it for each
//! other creature you control.
//! Plot {1}{W} (You may pay {1}{W} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURES: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]),
};

/// The entering creature is not on the battlefield yet, so the count is of the others.
static EACH_OTHER: Amount = Amount::Count(&Objects::Other(&CREATURES));

pub static CARD: CardDef = Printed::SheriffOfSafePassage
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &EACH_OTHER,
        )),
        Ability::plot(mana("{1}{W}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
