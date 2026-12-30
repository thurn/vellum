// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromar, the Banisher {3}{W}{U}{B}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Dromar deals combat damage to a player, you may pay {2}{U}. If you do, choose a color,
//! then return all creatures of that color to their owners' hands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromarTheBanisher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}{U}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    choose_value(you(), ChosenKind::Color),
                    return_to_hand(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Chosen(ChosenKind::Color),
                    ]))),
                ]),
            ),
        ])),
    ])
    .card();
