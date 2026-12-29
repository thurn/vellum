// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampant Rejuvenator {3}{G}
//! Creature — Plant Hydra, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! When this creature dies, search your library for up to X basic land cards, where X is this
//! creature's power, put them onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampantRejuvenator
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::Power(Objects::This),
                found: Found::OntoBattlefield,
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::Name), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
