//! Sticky Kavu Daredevil.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&may(you(), &return_to_hand(target())))],
    &[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))],
);
