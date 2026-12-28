// Generated from the card store by `just card header`: notes go below the end marker.
//! Experiment Kraj {2}{G}{G}{U}{U}
//! Legendary Creature — Ooze Mutant, 4/6
//!
//! Experiment Kraj has all activated abilities of each other creature with a +1/+1 counter on it.
//! {T}: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Every creature but this one, whoever controls it, with a +1/+1 counter on it.
static LENT: Lent = Lent {
    from: LentFrom::Battlefield(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::OneOf(&this())),
        with_counter(CounterKind::PlusOne),
    ])),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::ExperimentKraj
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KRAJ: &str = Card::ExperimentKraj;
    const SHADE: &str = Card::FrozenShade;

    pub const SCENARIOS: &[Scenario] = &[
        // An opponent's creature with a counter lends its ability, which works on Experiment Kraj.
        // The counter on Experiment Kraj itself lends it nothing.
        Scenario::new("Experiment Kraj uses the ability of any other creature with a counter")
            .interaction(&[SHADE])
            .permanents(
                P0,
                &[
                    Permanent::new(KRAJ).counters(CounterKind::PlusOne, 1),
                    Permanent::new(Card::Swamp),
                ],
            )
            .permanents(
                P1,
                &[Permanent::new(SHADE).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.activates_lent(KRAJ, 0, 0),
                Resolve,
                ME.pt(KRAJ, 6, 8),
                THEM.pt(SHADE, 1, 2),
            ]),
    ];
}
