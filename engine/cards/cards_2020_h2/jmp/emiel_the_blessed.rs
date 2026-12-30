// Generated from the card store by `just card header`: notes go below the end marker.
//! Emiel the Blessed {2}{W}{W}
//! Legendary Creature — Unicorn, 4/4
//!
//! {3}: Exile another target creature you control, then return it to the battlefield under its
//! owner's control.
//! Whenever another creature you control enters, you may pay {G/W}. If you do, put a +1/+1 counter
//! on it. If it's a Unicorn, put two +1/+1 counters on it instead. ({G/W} can be paid with either
//! {G} or {W}.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[creature(), yours()])),
);

pub static CARD: CardDef = Printed::EmielTheBlessed
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}")))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[creature(), yours()]),
                )
                .other(),
            )
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
        Ability::triggered(&ANOTHER_ENTERS).effect(&sequence(&[
            may_pay(you(), mana("{G/W}")),
            if_then(
                if_you_do(),
                &if_else(
                    Condition::Is(Objects::TriggeredOn, Filter::Subtype(Subtype::Unicorn)),
                    &add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 2),
                    &add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
                ),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
