// Generated from the card store by `just card header`: notes go below the end marker.
//! Darigaaz, the Igniter {3}{B}{R}{G}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Darigaaz deals combat damage to a player, you may pay {2}{R}. If you do, choose a
//! color, then that player reveals their hand and Darigaaz deals damage to the player equal to the
//! number of cards of that color revealed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarigaazTheIgniter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}{R}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    choose_value(you(), ChosenKind::Color),
                    reveal(hand_of(&that_player())),
                    Effect::DealDamage {
                        to: Recipients::Players(that_player()),
                        amount: Amount::Count(&cards_in(
                            Zone::Hand,
                            &that_player(),
                            Filter::Chosen(ChosenKind::Color),
                        )),
                    },
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Darigaaz deals damage for each card of the chosen color in hand")
                .interaction(&[Card::LightningBolt])
                .battlefield(
                    P0,
                    &[
                        Card::DarigaazTheIgniter,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(
                    P1,
                    &[Card::LightningBolt, Card::LightningBolt, Card::Island],
                )
                .actions(&[
                    ME.attacks_with(Card::DarigaazTheIgniter),
                    ME.yes(),
                    ME.chooses_color(Colors::RED),
                    THEM.life(12),
                ]),
        ];
}
