// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormkeld Vanguard {4}{G}{G}
//! Creature — Giant Warrior, 6/7
//!
//! This creature can't be blocked by creatures with power 2 or less.
//!
//! Bear Down {1}{G}
//! Sorcery — Adventure
//!
//! Destroy target artifact or enchantment. (Then exile this card. You may cast the creature later
//! from exile.)
// End of the generated card header.
// Provisional (unread 345e6855f1ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StormkeldVanguard,
    PrintedShape::StormkeldVanguard,
    &[
        Printed::StormkeldVanguard.abilities(&[Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        ))]),
        Printed::BearDown.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target()))]),
    ],
);
