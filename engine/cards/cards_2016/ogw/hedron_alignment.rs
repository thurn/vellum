// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedron Alignment {2}{U}
//! Enchantment
//!
//! Hexproof
//! At the beginning of your upkeep, you may reveal your hand. If you do, you win the game if you
//! own a card named Hedron Alignment in exile, in your hand, in your graveyard, and on the
//! battlefield.
//! {1}{U}: Scry 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HEDRON: Filter = Filter::Named("Hedron Alignment");

/// The copies on the battlefield count by who owns them, so one that an opponent controls does too.
/// A token copy is no card.
const ON_THE_BATTLEFIELD: Objects = permanents(Filter::All(&[
    HEDRON,
    Filter::Owned(&Players::You),
    Filter::Not(&Filter::Token),
]));

/// A card exiled face down has no name, so it doesn't count.
const IN_EXILE: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[HEDRON, Filter::Owned(&Players::You)]),
};

const OWNED_IN_EACH_ZONE: Condition = Condition::All(&[
    exists(&IN_EXILE),
    exists(&cards_in(Zone::Hand, &Players::You, HEDRON)),
    exists(&cards_in(Zone::Graveyard, &Players::You, HEDRON)),
    exists(&ON_THE_BATTLEFIELD),
]);

pub static CARD: CardDef = Printed::HedronAlignment
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &Effect::Reveal(hand_of(&you()))),
            if_then(if_you_do(), &if_then(OWNED_IN_EACH_ZONE, &win_game(you()))),
        ])),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&scry(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HEDRON: &str = Card::HedronAlignment;
    const OFFERING: &str = Card::HarmlessOffering;

    /// A copy in each of the four zones, the turn before the upkeep.
    const COLLECTED: Scenario = Scenario::setup()
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[HEDRON])
        .hand(P0, &[HEDRON])
        .graveyard(P0, &[HEDRON])
        .exile(P0, &[HEDRON]);

    pub const SCENARIOS: &[Scenario] = &[
        COLLECTED
            .titled("a copy in each of the four zones wins the game")
            .actions(&[advance_to(3, TurnStep::Upkeep), Resolve, ME.yes(), wins(ME)]),
        COLLECTED
            .titled("a player who doesn't reveal their hand can't win")
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                advance_to(3, TurnStep::Draw),
                ME.has(Zone::Hand, HEDRON, 1),
            ]),
        COLLECTED
            .titled("no copy in exile wins nothing")
            .exile(P0, &[])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                advance_to(3, TurnStep::Draw),
                ME.has(Zone::Hand, HEDRON, 1),
            ]),
        // The copy whose ability is on the stack goes to the graveyard, so the only one left on
        // the battlefield is the one that the opponent controls and its owner gave away.
        COLLECTED
            .titled("a copy that you own and an opponent controls is on the battlefield")
            .interaction(&[OFFERING, Card::Disenchant])
            .battlefield(
                P0,
                &[
                    HEDRON,
                    HEDRON,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[HEDRON, OFFERING, Card::Disenchant])
            .graveyard(P0, &[])
            .actions(&[
                ME.casts(OFFERING),
                ME.targets(HEDRON),
                Resolve,
                THEM.controls(HEDRON, 1),
                advance_to(3, TurnStep::Upkeep),
                ME.casts(Card::Disenchant),
                Resolve,
                ME.controls(HEDRON, 0),
                ME.has(Zone::Graveyard, HEDRON, 1),
                Resolve,
                ME.yes(),
                wins(ME),
            ]),
        // The ruling of January 22, 2016: "The Hedron Alignment in exile must be face up."
        COLLECTED
            .titled("a copy exiled face down doesn't count")
            .interaction(&[Card::InverterOfTruth, Card::Disenchant])
            .battlefield(
                P0,
                &[
                    HEDRON,
                    HEDRON,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[HEDRON, Card::InverterOfTruth, Card::Disenchant])
            .graveyard(P0, &[Card::Forest])
            .library(P0, &[HEDRON])
            .exile(P0, &[])
            .actions(&[
                ME.casts(Card::InverterOfTruth),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Exile, 1),
                ME.casts(Card::Disenchant),
                Resolve,
                ME.has(Zone::Graveyard, HEDRON, 1),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                advance_to(3, TurnStep::Draw),
                ME.controls(HEDRON, 1),
            ]),
    ];
}
