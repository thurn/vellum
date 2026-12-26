// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebirth {3}{G}{G}{G}
//! Sorcery
//!
//! Remove this card from your deck before playing if you're not playing for ante.
//! Each player may ante the top card of their library. If a player does, that player's life total
//! becomes 20.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rebirth
    .abilities(&[
        Ability::ONLY_FOR_ANTE,
        Ability::spell().effect(&for_each_player(
            each_player(),
            &sequence(&[
                may(
                    that_player(),
                    &Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(top_of_library(
                        &Players::ThatPlayer,
                        1,
                    )))),
                ),
                if_then(Condition::Did, &set_life(that_player(), Amount::Fixed(20))),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAST: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Forest; 6])
        .hand(P0, &[Card::Rebirth])
        .life(P0, 3)
        .life(P1, 5);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("Only the player who antes has their life total become 20")
            .library(P0, &[Card::Plains, Card::Island])
            .library(P1, &[Card::Mountain, Card::Island])
            .actions(&[
                ME.casts(Card::Rebirth),
                Resolve,
                ME.yes(),
                THEM.no(),
                ME.has(Zone::Ante, Card::Plains, 1),
                THEM.has_cards(Zone::Ante, 0),
                ME.life(20),
                THEM.life(5),
            ]),
        CAST.titled("A player with an empty library antes nothing")
            .library(P0, &[Card::Plains, Card::Island])
            .library(P1, &[])
            .actions(&[
                ME.casts(Card::Rebirth),
                Resolve,
                ME.no(),
                ME.has_cards(Zone::Ante, 0),
                THEM.has_cards(Zone::Ante, 0),
                ME.life(3),
                THEM.life(5),
            ]),
    ];
}
