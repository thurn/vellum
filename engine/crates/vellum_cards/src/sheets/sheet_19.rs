//! Sticker sheet 19, "Eternal Acrobat Toast".
//!
//! {TK}{TK} — Whenever this creature deals combat damage to a player, exile target creature you
//! control, then return it to the battlefield under its owner's control.
//! {TK}{TK}{TK} — {T}: Untap another target permanent.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
    ],
    &[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
        .effect(&Effect::Untap(target()))],
);
