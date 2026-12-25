// Generated from the card store by `just card header`: notes go below the end marker.
//! Ecstatic Awakener {B}
//! Creature — Human Wizard, 1/1
//!
//! {2}{B}, Sacrifice another creature: Draw a card, then transform this creature. Activate only
//! once each turn.
//!
//! Awoken Demon
//! Creature — Demon, 4/4
// End of the generated card header.
// Provisional (unread 8b96d92d7d97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::EcstaticAwakener,
    PrintedShape::EcstaticAwakener,
    &[
        Printed::EcstaticAwakener.abilities(&[Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .once_each_turn()
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[draw(you(), 1), transform(this())]))]),
        Printed::AwokenDemon,
    ],
);
