//! Sticker sheet 41, "Notorious Sliver War".
//!
//! {TK}{TK} — {5}: Creatures you control get +1/+1 until end of turn.
//! {TK}{TK}{TK} — Protection from creatures with two or more creature types

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::mana(mana("{5}"))).effect(&modify(
        permanents(Filter::All(&[creature(), yours()])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(&Filter::All(&[
            creature(),
            Filter::CreatureTypeCountAtLeast(2),
        ])))],
    })],
);
