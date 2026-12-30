// Generated from the card store by `just card header`: notes go below the end marker.
//! Saprazzan Skerry
//! Land
//!
//! This land enters tapped with two depletion counters on it.
//! {T}, Remove a depletion counter from this land: Add {U}{U}. If there are no depletion counters
//! on this land, sacrifice it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaprazzanSkerry
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Depletion,
            &Amount::Fixed(2),
        ))
        .in_paragraph_before(),
        Ability::mana_then(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Depletion)]),
            &sequence(&[
                add_mana(you(), ManaSet::of(ManaColor::Blue, 2)),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Depletion),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ),
                    &sacrifice(this()),
                ),
            ]),
        ),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::Name), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
