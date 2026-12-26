// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Gate Restoration {4}{U}{U}{U}
//! Sorcery
//!
//! Draw cards equal to the number of cards in your hand plus one. You have no maximum hand size for
//! the rest of the game.
//!
//! Sea Gate, Reborn
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SeaGateRestoration,
    PrintedShape::SeaGateRestoration,
    &[
        Printed::SeaGateRestoration.abilities(&[Ability::spell().effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Sum(&Amount::Count(&hand_of(&Players::You)), &Amount::Fixed(1)),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                    when: When::AsUsual,
                },
                Duration::Indefinite,
            ),
        ]))]),
        Printed::SeaGateReborn.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        ]),
    ],
);
