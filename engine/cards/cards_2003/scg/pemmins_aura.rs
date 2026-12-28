// Generated from the card store by `just card header`: notes go below the end marker.
//! Pemmin's Aura {1}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {U}: Untap enchanted creature.
//! {U}: Enchanted creature gains flying until end of turn.
//! {U}: Enchanted creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
//! {1}: Enchanted creature gets +1/-1 or -1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PemminsAura
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Untap(Objects::AttachedTo)),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(ManaCost::generic(1))).effect(&one_of(&[
            modify(
                Objects::AttachedTo,
                &[Modification::ModifyPt(1, -1)],
                Duration::EndOfTurn,
            ),
            modify(
                Objects::AttachedTo,
                &[Modification::ModifyPt(-1, 1)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
