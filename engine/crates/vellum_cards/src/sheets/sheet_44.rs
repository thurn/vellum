//! Sticker sheet 44, "Trained Blessed Mind".
//!
//! {TK}{TK} — {T}: Exile target card from a graveyard.
//! {TK}{TK}{TK} — Threshold — As long as seven or more cards are in your graveyard, this creature
//! gets +4/+0 and has trample.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&exile(target()))],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[
            Modification::ModifyPt(4, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })],
);
