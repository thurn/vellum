// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Dilophosaurus {2}{B}
//! Creature — Dinosaur, 3/2
//!
//! Whenever this creature enters or attacks, put a -1/-1 counter on up to one target creature.
//! Creatures your opponents control with -1/-1 counters on them can't block.
// End of the generated card header.
// Provisional (unread e096f8b8da00, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = add_counters(target(), CounterKind::MinusOne, 1);

pub static CARD: CardDef = Printed::SpittingDilophosaurus
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                with_counter(CounterKind::MinusOne),
            ]))),
            when: When::Never,
        }),
    ])
    .card();
