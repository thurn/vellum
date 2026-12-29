// Generated from the card store by `just card header`: notes go below the end marker.
//! Olinda the Oblivious {3}{B}
//! Legendary Creature — Skunk Rogue, 3/3
//!
//! Whenever Olinda enters or attacks, for each opponent, put an odor counter on up to one target
//! creature that player controls without an odor counter on it. Each of those creatures has "At the
//! beginning of your upkeep, you lose 2 life" for as long as it has an odor counter on it. (They
//! continue to smell after Olinda has left the battlefield.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::OlindaTheOblivious
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&with_counter(CounterKind::Odor)),
                ]),
            )
            .for_each_opponent(),
        )
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Odor, 1),
            modify(
                target(),
                &[Modification::grant(0)],
                Duration::WhileAffectedHas(CounterKind::Odor),
            ),
        ]))])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 2)),
    ])
    .card();
