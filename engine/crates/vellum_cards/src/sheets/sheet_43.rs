//! Sticker sheet 43, "Vampire Champion Fury".
//!
//! {TK}{TK} — Hellbent — This creature gets +3/+3 as long as you have no cards in hand.
//! {TK}{TK}{TK}{TK} — {2}, Sacrifice this creature: It deals X damage divided as you choose among
//! any number of target creatures, where X is its power.

use super::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::ModifyPt(3, 3)],
    })],
    &[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature().range(0, u8::MAX))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&Amount::Power(Objects::This)),
                },
            }),
    ],
);
