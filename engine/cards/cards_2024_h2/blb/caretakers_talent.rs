// Generated from the card store by `just card header`: notes go below the end marker.
//! Caretaker's Talent {2}{W}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Whenever one or more tokens you control enter, draw a card. This ability triggers only once each
//! turn.
//! {W}: Level 2
//! When this Class becomes level 2, create a token that's a copy of target token you control.
//! {3}{W}: Level 3
//! Creature tokens you control get +2/+2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::CaretakersTalent
    .abilities(&[
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[Filter::Token, yours()])),
            )
            .batched(),
        )
        .triggers_once_each_turn()
        .effect(&draw(you(), 1)),
        Ability::level(2, Cost::mana(mana("{W}"))),
        Ability::becomes_class_level::<2>()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Token,
                yours(),
            ])))
            .effect(&create_copy(you(), target())),
        Ability::level(3, Cost::mana(mana("{3}{W}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Token, yours()])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        })
        .at_class_level(3),
    ])
    .card();
