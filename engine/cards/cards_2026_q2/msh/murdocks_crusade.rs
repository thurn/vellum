// Generated from the card store by `just card header`: notes go below the end marker.
//! Murdock's Crusade {1}{W}
//! Sorcery
//!
//! Teamwork 4 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 4 or more.)
//! Choose one. If this spell was cast using teamwork, choose both instead.
//! • Street Justice — Exile target creature with toughness 4 or greater.
//! • Legal Justice — Exile target enchantment with mana value 4 or greater.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurdocksCrusade
    .abilities(&[Ability::modal(&Modal::both_if_teamwork(&[
        Mode::new(
            &exile(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                toughness_at_least(4),
            ]))],
        )
        .costed(ManaCost::NONE, Some("Street Justice")),
        Mode::new(
            &exile(target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                mana_value_at_least(4),
            ]))],
        )
        .costed(ManaCost::NONE, Some("Legal Justice")),
    ]))])
    .casting(&[CastingOption::Teamwork(4)])
    .card();
