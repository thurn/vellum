// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Hydra {1}{R}
//! Creature — Hydra, 1/1
//!
//! {1}{R}{R}: Put a +1/+1 counter on this creature.
//! {T}, Remove all +1/+1 counters from this creature: It deals damage to any target equal to the
//! number of +1/+1 counters removed this way.
// End of the generated card header.
// Provisional (unread 7f8f8ad4d7c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MoltenHydra
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}{R}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_all(CounterKind::PlusOne),
        ]))
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Paid(PaidAmount::CountersPaid),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
