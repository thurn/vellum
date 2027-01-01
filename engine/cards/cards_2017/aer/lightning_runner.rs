// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Runner {3}{R}{R}
//! Creature — Human Warrior, 2/2
//!
//! Double strike, haste
//! Whenever this creature attacks, you get {E}{E} (two energy counters), then you may pay eight
//! {E}. If you pay, untap all creatures you control, and after this phase, there is an additional
//! combat phase.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningRunner
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::HASTE))
    .abilities(&[whenever_attacks(&sequence(&[
        add_player_counters(you(), CounterKind::Energy, 2),
        may_pay_cost(
            you(),
            Cost::of_parts(&[CostPart::PayCounters(CounterKind::Energy, 8)]),
        ),
        if_then(
            if_you_do(),
            &sequence(&[
                Effect::Untap(permanents(creature_you_control())),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop, Join::And])
        .says_if_you_pay()])
    .card();
