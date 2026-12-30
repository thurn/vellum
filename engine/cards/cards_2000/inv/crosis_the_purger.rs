// Generated from the card store by `just card header`: notes go below the end marker.
//! Crosis, the Purger {3}{U}{B}{R}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Crosis deals combat damage to a player, you may pay {2}{B}. If you do, choose a color,
//! then that player reveals their hand and discards all cards of that color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrosisThePurger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}{B}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    choose_value(you(), ChosenKind::Color),
                    reveal(hand_of(&that_player())),
                    discard_cards(cards_in(
                        Zone::Hand,
                        &that_player(),
                        Filter::Chosen(ChosenKind::Color),
                    )),
                ]),
            ),
        ])),
    ])
    .card();
