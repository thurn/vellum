// Generated from the card store by `just card header`: notes go below the end marker.
//! Cocoon {G}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, tap enchanted creature and put three pupa counters on this Aura.
//! Enchanted creature doesn't untap during your untap step if this Aura has a pupa counter on it.
//! At the beginning of your upkeep, remove a pupa counter from this Aura. If you can't, sacrifice
//! it, put a +1/+1 counter on enchanted creature, and that creature gains flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cocoon
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(creature_you_control())),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            add_counters(this(), CounterKind::Pupa, 3),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .only_if(&Condition::Is(
            Objects::This,
            with_counter(CounterKind::Pupa),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            remove_counters(this(), CounterKind::Pupa, 1),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[
                    sacrifice(this()),
                    add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1),
                    modify(
                        Objects::AttachedTo,
                        &[Modification::AddKeywords(Keywords::FLYING)],
                        Duration::Indefinite,
                    ),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
