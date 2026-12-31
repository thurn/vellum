// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungal Reaches
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Put a storage counter on this land.
//! {1}, Remove X storage counters from this land: Add X mana in any combination of {R} and/or {G}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FungalReaches
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Storage,
            1,
        )),
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::remove_x(CounterKind::Storage)]),
            &[Term::counted_each_of(
                (1 << ManaColor::Red.index()) | (1 << ManaColor::Green.index()),
                Amount::X,
            )],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LAND: &str = Card::FungalReaches;
    const SPELL: &str = Card::BallLightning;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ball Lightning is paid with one mana for each storage counter removed")
                .interaction(&[SPELL])
                .permanents(
                    P0,
                    &[Permanent::new(LAND).counters(CounterKind::Storage, 4)],
                )
                .hand(P0, &[SPELL])
                .actions(&[
                    ME.activates(LAND, 0),
                    ME.activates(LAND, 2),
                    ME.x(3),
                    ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 3 }),
                    ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 3 }),
                    ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 3 }),
                    ME.casts(SPELL),
                    ME.counters(LAND, CounterKind::Storage, 1),
                    Resolve,
                    ME.controls(SPELL, 1),
                ]),
        ];
}
