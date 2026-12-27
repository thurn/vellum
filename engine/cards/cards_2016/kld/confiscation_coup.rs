// Generated from the card store by `just card header`: notes go below the end marker.
//! Confiscation Coup {3}{U}{U}
//! Sorcery
//!
//! Choose target artifact or creature. You get {E}{E}{E}{E} (four energy counters), then you may
//! pay an amount of {E} equal to that permanent's mana value. If you do, gain control of it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConfiscationCoup
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::CREATURE),
        )))
        .effect(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 4),
            may_pay_cost(
                you(),
                Cost::part(&CostPart::PayCountersFor(
                    CounterKind::Energy,
                    &Amount::ManaValue(target()),
                )),
            ),
            if_then(
                if_you_do(),
                &modify(target(), &[Modification::Control], Duration::Indefinite),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COUP: &str = Card::ConfiscationCoup;
    const ORNITHOPTER: &str = Card::Ornithopter;

    pub const SCENARIOS: &[Scenario] = &[
        // The card's ruling: a permanent with mana value 0 is taken by paying no energy.
        Scenario::new("Confiscation Coup pays zero energy for Ornithopter")
            .hand(P0, &[COUP])
            .battlefield(P0, &[Card::Island; 5])
            .battlefield(P1, &[ORNITHOPTER])
            .actions(&[
                ME.casts(COUP),
                Resolve,
                ME.yes(),
                ME.controls(ORNITHOPTER, 1),
                ME.player_counters(CounterKind::Energy, 4),
            ]),
    ];
}
