// Generated from the card store by `just card header`: notes go below the end marker.
//! Die Young {1}{B}
//! Sorcery
//!
//! Choose target creature. You get {E}{E} (two energy counters), then you may pay any amount of
//! {E}. The creature gets -1/-1 until end of turn for each {E} paid this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DieYoung
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 2),
            may_pay_any_counters(Players::You, CounterKind::Energy),
            modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::ThatMany,
                    &Amount::ThatMany,
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The instant in hand keeps priority in the turn of the spell, while its change lasts.
        // Paying no energy changes nothing, and the energy stays.
        Scenario::new("Die Young with no energy paid")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::DieYoung, Card::LightningBolt])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Mountain])
            .battlefield(P1, &[Card::CrawWurm])
            .actions(&[
                ME.casts(Card::DieYoung),
                Resolve,
                ME.chooses_number(0),
                ME.player_counters(CounterKind::Energy, 2),
                THEM.pt(Card::CrawWurm, 6, 4),
            ]),
        // Energy the player already held may be paid with the two just gained.
        Scenario::new("Die Young pays energy already held")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::DieYoung, Card::LightningBolt])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Mountain])
            .battlefield(P1, &[Card::CrawWurm])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 2,
                }],
            )
            .actions(&[
                ME.casts(Card::DieYoung),
                Resolve,
                ME.chooses_number(3),
                stack(0),
                ME.player_counters(CounterKind::Energy, 1),
                THEM.pt(Card::CrawWurm, 3, 1),
            ]),
    ];
}
