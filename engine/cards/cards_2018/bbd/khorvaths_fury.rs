// Generated from the card store by `just card header`: notes go below the end marker.
//! Khorvath's Fury {4}{R}
//! Sorcery
//!
//! For each player, choose friend or foe. Each friend discards all cards from their hand, then
//! draws that many cards plus one. Khorvath's Fury deals damage to each foe equal to the number of
//! cards in their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FRIENDS: Players = Players::WithNumber(NumberRank::Chose(0));
const FOES: Players = Players::WithNumber(NumberRank::Chose(1));

pub static CARD: CardDef = Printed::KhorvathsFury
    .abilities(&[Ability::spell().effect(&Effect::collect_options(
        each_player(),
        you(),
        &["friend", "foe"],
        &[
            sequence(&[
                discard_cards(hand_of(&FRIENDS)),
                for_each_player(
                    FRIENDS,
                    &Effect::Draw {
                        player: Players::ThatPlayer,
                        count: Amount::Plus(1, &Amount::DiscardedThisWayBy(Players::ThatPlayer)),
                    },
                ),
            ]),
            Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[(
                    Recipients::Players(FOES),
                    Amount::Count(&hand_of(&Players::ThatPlayer)),
                )],
            }),
        ],
    ))])
    .card();
