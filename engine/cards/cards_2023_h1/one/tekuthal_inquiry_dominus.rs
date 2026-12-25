// Generated from the card store by `just card header`: notes go below the end marker.
//! Tekuthal, Inquiry Dominus {2}{U}{U}
//! Legendary Creature — Phyrexian Horror, 3/5
//!
//! Flying
//! If you would proliferate, proliferate twice instead.
//! {1}{U/P}{U/P}, Remove three counters from among other artifacts, creatures, and planeswalkers
//! you control: Put an indestructible counter on Tekuthal. ({U/P} can be paid with either {U} or 2
//! life.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PERMANENTS_WITH_COUNTERS: Filter = Filter::Types(
    Types::ARTIFACT
        .union(Types::CREATURE)
        .union(Types::PLANESWALKER),
);

pub static CARD: CardDef = Printed::TekuthalInquiryDominus
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::multiplies_proliferating(Players::You, 2)),
        Ability::activated(Cost::of(
            mana("{1}{U/P}{U/P}"),
            &[CostPart::remove_any_counters_among_others(
                3,
                PERMANENTS_WITH_COUNTERS,
            )],
        ))
        .effect(&add_counters(this(), CounterKind::Indestructible, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
