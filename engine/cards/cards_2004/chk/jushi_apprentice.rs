// Generated from the card store by `just card header`: notes go below the end marker.
//! Jushi Apprentice {1}{U}
//! Creature — Human Wizard, 1/2
//!
//! {2}{U}, {T}: Draw a card. If you have nine or more cards in hand, flip this creature.
//!
//! Tomoya the Revealer
//! Legendary Creature — Human Wizard, 2/3
//!
//! {3}{U}{U}, {T}: Target player draws X cards, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAND: Amount = Amount::Count(&hand_of(&Players::You));

pub static CARD: CardDef = card_with_shape(
    Card::JushiApprentice,
    PrintedShape::JushiApprentice,
    &[
        Printed::JushiApprentice.abilities(&[Ability::activated(Cost::of(
            mana("{2}{U}"),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            if_then(
                Condition::Compare(HAND, Comparison::AtLeast, Amount::Fixed(9)),
                &flip(this()),
            ),
        ]))]),
        Printed::TomoyaTheRevealer.abilities(&[Ability::activated(Cost::of(
            mana("{3}{U}{U}"),
            &[CostPart::TAP],
        ))
        .where_x()
        .target(&TargetSpec::player())
        .effect(&Effect::Draw {
            player: target_player(),
            count: HAND,
        })]),
    ],
);
