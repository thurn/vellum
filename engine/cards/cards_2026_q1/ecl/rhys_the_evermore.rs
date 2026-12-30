// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhys, the Evermore {1}{W}
//! Legendary Creature — Elf Warrior, 2/2
//!
//! Flash
//! When Rhys enters, another target creature you control gains persist until end of turn. (When it
//! dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control
//! with a -1/-1 counter on it.)
//! {W}, {T}: Remove any number of counters from target creature you control. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhysTheEvermore
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::All(&[creature(), yours()]))
                    .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), yours()]),
            ))
            .effect(&Effect::Choice(ChoiceEffect::Counters(
                CounterChoice::RemoveAnyKindsAmong { among: target() },
            )))
            .as_a_sorcery(),
    ])
    .grants(&[Ability::persist()])
    .card();
