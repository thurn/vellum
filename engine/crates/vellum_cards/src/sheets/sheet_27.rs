//! Sticker sheet 27, "Squid Fire Knight".
//!
//! {TK}{TK} — {T}: The next time target player would roll one or more dice this turn, instead
//! they roll that many dice plus one, then you choose one of those rolls to ignore.
//! {TK}{TK}{TK} — Protection from odd mana values

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Player, Filter::Any))
        .effect(&replace_until(
            &Replacement::extra_die_you_ignore(target_player()),
            Duration::EndOfTurn,
        ))],
    &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &const { mana_value_odd() },
        ))],
    })],
);
