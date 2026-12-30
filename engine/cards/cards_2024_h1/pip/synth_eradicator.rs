// Generated from the card store by `just card header`: notes go below the end marker.
//! Synth Eradicator {2}{R}
//! Artifact Creature — Synth Soldier, 3/3
//!
//! Haste
//! Whenever this creature attacks, exile the top card of your library. You may get {E}{E} (two
//! energy counters). If you don't, you may play that card this turn.
//! {T}, Pay {E}{E}{E}: This creature deals 3 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynthEradicator
    .keywords(Keywords::HASTE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            may(you(), &add_player_counters(you(), CounterKind::Energy, 2)),
            if_then(
                Condition::Not(&Condition::Did),
                &permit_cast(
                    you(),
                    Objects::ExiledThisWay,
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ),
        ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 3),
        ]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SYNTH: &str = Card::SynthEradicator;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("declining the energy lets the exiled land be played")
                .battlefield(P0, &[SYNTH])
                .library(P0, &[Card::Forest, Card::Island])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(SYNTH),
                    ME.no(),
                    ME.has(Zone::Exile, Card::Forest, 1),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.plays(Card::Forest),
                    ME.controls(Card::Forest, 1),
                ]),
        ];
}
