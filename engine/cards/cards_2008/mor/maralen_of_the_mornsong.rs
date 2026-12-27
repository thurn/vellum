// Generated from the card store by `just card header`: notes go below the end marker.
//! Maralen of the Mornsong {1}{B}{B}
//! Legendary Creature — Elf Wizard, 2/3
//!
//! Players can't draw cards.
//! At the beginning of each player's draw step, that player loses 3 life, searches their library
//! for a card, puts it into their hand, then shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaralenOfTheMornsong
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_DRAW_CARDS),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer)).effect(&sequence(
            &[
                lose_life(that_player(), 3),
                search(that_player(), Filter::Any, Found::ToHand),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MARALEN: &str = Card::MaralenOfTheMornsong;
    const LOAM: &str = Card::LifeFromTheLoam;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Maralen's controller loses 3 life and searches instead of drawing")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[MARALEN])
            .library(P0, &[Card::Island, Card::Plains])
            .actions(&[
                advance_to(3, TurnStep::Draw),
                Resolve,
                ME.picks(Card::Plains),
                ME.life(17),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        // The loss of life is no payment, so the search still happens before the player with 3
        // life loses the game.
        Scenario::new("a player at 3 life still searches, then loses to Maralen")
            .at(3, P0, TurnStep::Upkeep)
            .life(P0, 3)
            .battlefield(P0, &[MARALEN])
            .library(P0, &[Card::Island, Card::Plains])
            .actions(&[
                advance_to(3, TurnStep::Draw),
                Resolve,
                ME.picks(Card::Plains),
                ME.life(0),
                ME.has(Zone::Hand, Card::Plains, 1),
                wins(THEM),
            ]),
        Scenario::new("nobody loses for an empty library under Maralen")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[MARALEN])
            .library(P0, &[])
            .actions(&[
                advance_to(3, TurnStep::Draw),
                Resolve,
                ME.life(17),
                ME.has_cards(Zone::Hand, 0),
                advance_to(3, TurnStep::PrecombatMain),
            ]),
        Scenario::new("no player draws from a spell under Maralen")
            .battlefield(P0, &[MARALEN, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Prop::UntargetedSpell])
            .actions(&[
                ME.casts(Prop::UntargetedSpell),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        // A draw that can't happen can't be replaced, so the dredge is never offered.
        Scenario::new("dredge can't replace a draw under Maralen")
            .interaction(&[LOAM])
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[MARALEN])
            .graveyard(P0, &[LOAM])
            .library(P0, &[Card::Island, Card::Plains, Card::Swamp, Card::Forest])
            .actions(&[
                advance_to(3, TurnStep::Draw),
                Resolve,
                ME.picks(Card::Plains),
                ME.has(Zone::Graveyard, LOAM, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Maralen triggers on each of three players' draw steps")
            .seats(3)
            .battlefield(P0, &[MARALEN])
            .library(P1, &[Card::Island, Card::Plains])
            .library(P2, &[Card::Island, Card::Swamp])
            .actions(&[
                ME.done_attacking(),
                advance_to(2, TurnStep::Draw),
                Resolve,
                THEM.picks(Card::Plains),
                THEM.life(17),
                THEM.has(Zone::Hand, Card::Plains, 1),
                advance_to(3, TurnStep::Draw),
                Resolve,
                Player(P2).picks(Card::Swamp),
                Player(P2).life(17),
                Player(P2).has(Zone::Hand, Card::Swamp, 1),
            ]),
    ];
}
