// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune-Tail, Kitsune Ascendant {2}{W}
//! Legendary Creature — Fox Monk, 2/2
//!
//! When you have 30 or more life, flip Rune-Tail.
//!
//! Rune-Tail's Essence
//! Legendary Enchantment
//!
//! Prevent all damage that would be dealt to creatures you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = card_with_shape(
    Card::RuneTailKitsuneAscendant,
    PrintedShape::RuneTailKitsuneAscendant,
    &[
        Printed::RuneTailKitsuneAscendant.abilities(&[Ability::triggered(&Trigger::state(
            &Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(30),
            ),
        ))
        .effect(&flip(this()))]),
        Printed::RuneTailsEssence.abilities(&[Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(permanents(creature_you_control()))),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        })]),
    ],
);
