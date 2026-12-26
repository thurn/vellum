// Generated from the card store by `just card header`: notes go below the end marker.
//! Saving Grace {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature you control
//! When this Aura enters, all damage that would be dealt this turn to you and permanents you
//! control is dealt to enchanted creature instead.
//! Enchanted creature gets +0/+3.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_YOU_AND_YOURS: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Both(Players::You, permanents(yours()))),
    combat: None,
};

pub static CARD: CardDef = Printed::SavingGrace
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        when_enters(&Effect::ReplaceDamage {
            matching: &TO_YOU_AND_YOURS,
            rewrite: Rewrite::DealtTo(Objects::AttachedTo),
            duration: Duration::EndOfTurn,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 3)],
        }),
    ])
    .card();
