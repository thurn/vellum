// Generated from the card store by `just card header`: notes go below the end marker.
//! Harnessed Lightning {1}{R}
//! Instant
//!
//! Choose target creature. You get {E}{E}{E} (three energy counters), then you may pay any amount
//! of {E}. Harnessed Lightning deals that much damage to that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarnessedLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 3),
            may_pay_any_counters(Players::You, CounterKind::Energy),
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LIGHTNING: &str = Card::HarnessedLightning;

    pub const SCENARIOS: &[Scenario] = &[
        // Paying no energy deals no damage, and the energy stays.
        Scenario::new("Harnessed Lightning with no energy paid")
            .hand(P0, &[LIGHTNING])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(LIGHTNING),
                Resolve,
                ME.chooses_number(0),
                ME.player_counters(CounterKind::Energy, 3),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
