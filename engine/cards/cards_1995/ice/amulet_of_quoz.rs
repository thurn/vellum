// Generated from the card store by `just card header`: notes go below the end marker.
//! Amulet of Quoz {6}
//! Artifact
//!
//! Remove this card from your deck before playing if you're not playing for ante.
//! {T}, Sacrifice this artifact: Target opponent may ante the top card of their library. If they
//! don't, you flip a coin. If you win the flip, that player loses the game. If you lose the flip,
//! you lose the game. Activate only during your upkeep.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmuletOfQuoz
    .abilities(&[
        Ability::ONLY_FOR_ANTE,
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may(
                    target_player(),
                    &Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(top_of_library(
                        &target_player(),
                        1,
                    )))),
                ),
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[
                        flip_coin(you()),
                        if_else(
                            if_you_win_the_flip(),
                            &lose_game(target_player()),
                            &lose_game(you()),
                        ),
                    ]),
                ),
            ]))
            .during_your_upkeep(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UPKEEP: Scenario = Scenario::setup()
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[Card::AmuletOfQuoz]);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Amulet is cast as an artifact")
            .hand(P0, &[Card::AmuletOfQuoz])
            .battlefield(P0, &[Card::Plains; 6])
            .actions(&[
                ME.casts(Card::AmuletOfQuoz),
                Resolve,
                ME.controls(Card::AmuletOfQuoz, 1),
            ]),
        UPKEEP
            .titled("An opponent who antes prevents the coin flip")
            .library(P1, &[Card::Plains, Card::Island])
            .actions(&[
                ME.activates(Card::AmuletOfQuoz, 1),
                Resolve,
                THEM.yes(),
                THEM.has(Zone::Ante, Card::Plains, 1),
                ME.life(20),
                THEM.life(20),
            ]),
        UPKEEP
            .titled("A won flip after a refusal makes that player lose")
            .seed(0)
            .library(P1, &[Card::Plains, Card::Island])
            .actions(&[
                ME.activates(Card::AmuletOfQuoz, 1),
                Resolve,
                THEM.no(),
                wins(ME),
            ]),
        UPKEEP
            .titled("A lost flip makes you lose")
            .seed(2)
            .library(P1, &[])
            .actions(&[ME.activates(Card::AmuletOfQuoz, 1), Resolve, wins(THEM)]),
        Scenario::new("The targeted opponent loses among three players")
            .seats(3)
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::AmuletOfQuoz])
            .library(P2, &[])
            .battlefield(P1, &[Card::Plains])
            .battlefield(P2, &[Card::Island])
            .actions(&[
                ME.activates(Card::AmuletOfQuoz, 1),
                ME.targets_player(Player(P2)),
                Resolve,
                Player(P2).controls(Card::Island, 0),
                THEM.controls(Card::Plains, 1),
            ]),
    ];
}
