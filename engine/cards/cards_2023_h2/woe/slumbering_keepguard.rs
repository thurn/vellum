// Generated from the card store by `just card header`: notes go below the end marker.
//! Slumbering Keepguard {W}
//! Creature — Human Knight, 1/1
//!
//! Whenever an enchantment you control enters, scry 1.
//! {2}{W}: This creature gets +1/+1 until end of turn for each enchantment you control.
// End of the generated card header.
// Phase draft 971b2122c0c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SlumberingKeepguard
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&scry(you(), 1)),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]))),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
