// Generated from the card store by `just card header`: notes go below the end marker.
//! Jinxed Choker {3}
//! Artifact
//!
//! At the beginning of your end step, target opponent gains control of this artifact and puts a
//! charge counter on it.
//! At the beginning of your upkeep, this artifact deals damage to you equal to the number of charge
//! counters on it.
//! {3}: Put a charge counter on this artifact or remove one from it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JinxedChoker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::ControlBy(&target_player())],
                    Duration::Indefinite,
                ),
                add_counters(this(), CounterKind::Charge, 1),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .recipient_first()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(you()),
                amount: Amount::Counters(Objects::This, CounterKind::Charge),
            }),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&if_else(
            Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Charge),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &one_of(&[
                add_counters(this(), CounterKind::Charge, 1),
                remove_counters(this(), CounterKind::Charge, 1),
            ]),
            &add_counters(this(), CounterKind::Charge, 1),
        )),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
