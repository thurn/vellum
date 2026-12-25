// Generated from the card store by `just card header`: notes go below the end marker.
//! Foundry Champion {4}{R}{W}
//! Creature — Elemental Soldier, 4/4
//!
//! When this creature enters, it deals damage to any target equal to the number of creatures you
//! control.
//! {R}: This creature gets +1/+0 until end of turn.
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 89f32f11581d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FoundryChampion
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .recipient_first()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
