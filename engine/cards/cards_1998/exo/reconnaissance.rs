// Generated from the card store by `just card header`: notes go below the end marker.
//! Reconnaissance {W}
//! Enchantment
//!
//! {0}: Remove target attacking creature you control from combat and untap it. (If you activate
//! during end of combat, the creature will untap after it deals combat damage.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reconnaissance
    .abilities(&[Ability::activated(Cost::mana(ManaCost::generic(0)))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Attacking,
            yours(),
        ])))
        .effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                target(),
            ))),
            Effect::Untap(target()),
        ]))])
    .card();
