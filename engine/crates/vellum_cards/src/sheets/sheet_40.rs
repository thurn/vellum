//! Sticker sheet 40, "Wild Ogre Bupkis".
//!
//! {TK}{TK} — Whenever this creature attacks, put a +1/+1 counter on it.
//! {TK}{TK}{TK} — Metalcraft — This permanent has protection from noncreature permanents as long as
//! you control three or more artifacts.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[whenever_attacks(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[Modification::AddProtection(Protection::From(&Filter::All(
            &[
                Filter::InZone(Zone::Battlefield),
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ],
        )))],
    })],
);
