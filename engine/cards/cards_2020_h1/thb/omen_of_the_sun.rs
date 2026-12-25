// Generated from the card store by `just card header`: notes go below the end marker.
//! Omen of the Sun {2}{W}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, create two 1/1 white Human Soldier creature tokens and you gain 2
//! life.
//! {2}{W}, Sacrifice this enchantment: Scry 2.
// End of the generated card header.
// Provisional (unread 67f8abd29651, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Omen of the Sun
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::OmenOfTheSun
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &HUMAN_SOLDIER, 2),
            gain_life(you(), 2),
        ])),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::SACRIFICE]))
            .effect(&scry(you(), 2)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
