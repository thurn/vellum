// Generated from the card store by `just card header`: notes go below the end marker.
//! Torture Chamber {3}
//! Artifact
//!
//! At the beginning of your upkeep, put a pain counter on this artifact.
//! At the beginning of your end step, this artifact deals damage to you equal to the number of pain
//! counters on it.
//! {1}, {T}, Remove all pain counters from this artifact: It deals damage to target creature equal
//! to the number of pain counters removed this way.
// End of the generated card header.
// Provisional (unread 23d58c5b3c61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::TortureChamber
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Pain, 1)),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .recipient_first()
                .effect(&Effect::DealDamage {
                    to: Recipients::Players(you()),
                    amount: Amount::Counters(Objects::This, CounterKind::Pain),
                }),
            Ability::activated(Cost::of(
                mana("{1}"),
                &[CostPart::TAP, CostPart::remove_all(CounterKind::Pain)],
            ))
            .recipient_first()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Paid(PaidAmount::CountersPaid),
            }),
        ])
        .wordings(&[
            Wording::of(1).refers(&[(1, Reference::It)]),
            Wording::of(2).refers(&[(1, Reference::It)]),
        ])
        .card();
