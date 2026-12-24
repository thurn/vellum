// Generated from the card store by `just card header`: notes go below the end marker.
//! Static Prison {W}
//! Enchantment
//!
//! When this enchantment enters, exile target nonland permanent an opponent controls until this
//! enchantment leaves the battlefield. You get {E}{E} (two energy counters).
//! At the beginning of your first main phase, sacrifice this enchantment unless you pay {E}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaticPrison
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[nonland(), Filter::Whose(&Players::EachOpponent)]),
            ))
            .effect(&sequence(&[
                exile_until_this_leaves(target()),
                add_player_counters(you(), CounterKind::Energy, 2),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::part(&CostPart::PayCounters(CounterKind::Energy, 1)),
        )),
    ])
    .card();
