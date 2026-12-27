// Generated from the card store by `just card header`: notes go below the end marker.
//! Topplegeist {W}
//! Creature — Spirit, 1/1
//!
//! Flying
//! When this creature enters, tap target creature an opponent controls.
//! Delirium — At the beginning of each opponent's upkeep, if there are four or more card types
//! among cards in your graveyard, tap target creature that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

const OPPONENTS_CREATURE: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ]),
);

const THEIR_CREATURE: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::ThatPlayer),
    ]),
);

pub static CARD: CardDef = Printed::Topplegeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&OPPONENTS_CREATURE)
            .effect(&Effect::Tap(target())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&DELIRIUM)
            .target(&THEIR_CREATURE)
            .effect(&Effect::Tap(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GEIST: &str = Card::Topplegeist;
    // A wall with defender asks for no attacks on its controller's turn.
    const GIANT: &str = Card::WallOfStone;

    // Three players, and four card types in P0's graveyard: land, instant, sorcery and creature.
    const DELIRIUM: Scenario = Scenario::setup()
        .seats(3)
        .interaction(&[Card::LightningBolt, Card::Divination, Card::TormodsCrypt])
        .at(1, P0, TurnStep::End)
        .battlefield(P0, &[GEIST])
        .battlefield(P1, &[GIANT, Card::TormodsCrypt])
        .battlefield(P2, &[GIANT])
        .graveyard(
            P0,
            &[
                Card::Swamp,
                Card::LightningBolt,
                Card::Divination,
                Card::GrizzlyBears,
            ],
        )
        .library(P0, &[Card::Swamp; 3])
        .library(P1, &[Card::Swamp; 3])
        .library(P2, &[Card::Swamp; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        DELIRIUM
            .titled("Each opponent's upkeep affects only that player's creature")
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.tapped(GIANT, 1),
                Player(P2).tapped(GIANT, 0),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                Player(P2).tapped(GIANT, 1),
            ]),
        DELIRIUM
            .titled("Delirium lost in response stops the ability")
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                THEM.activates(Card::TormodsCrypt, 0),
                THEM.targets_player(ME),
                Resolve,
                Resolve,
                THEM.tapped(GIANT, 0),
            ]),
    ];
}
