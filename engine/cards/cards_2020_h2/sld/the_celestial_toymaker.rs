// Generated from the card store by `just card header`: notes go below the end marker.
//! The Celestial Toymaker {W}{U}{B}
//! Legendary Creature — Rogue Artificer, 2/4
//!
//! Whenever The Celestial Toymaker attacks, look at the top three cards of your library. Exile any
//! number of them in a face-down pile and the rest in a face-up pile. Defending player chooses one
//! of those piles. Put that pile into your hand.
//! At the beginning of each end step, each opponent loses 2 life for each spell or ability that
//! caused one or more players to guess or to group cards or permanents into a pile this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheCelestialToymaker
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(3),
            take: Taken::ExiledFaceDownPile {
                chooser: &Players::DefendingPlayer,
            },
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Times(
                    2,
                    &Amount::Tally(Players::EachPlayer, Tally::GuessesAndPiles, Span::ThisTurn),
                ),
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const TOYMAKER: &str = Card::TheCelestialToymaker;
    const FICTION: &str = Card::FactOrFiction;
    const ISLAND: &str = Card::Island;
    const SWAMP: &str = Card::Swamp;
    const PLAINS: &str = Card::Plains;

    const ATTACK: Scenario = Scenario::setup()
        .battlefield(P0, &[TOYMAKER])
        .library(P0, &[ISLAND, SWAMP, PLAINS, PLAINS, PLAINS]);

    pub const SCENARIOS: &[Scenario] = &[
        ATTACK
            .titled("The defending player gives the Toymaker's face-down pile")
            .actions(&[
                ME.attacks_with(TOYMAKER),
                Resolve,
                ME.picks_up_to(ISLAND),
                ME.done_picking(),
                THEM.chooses_number(0),
                ME.has(Zone::Hand, ISLAND, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Exile, 2),
                ME.has_cards(Zone::Graveyard, 0),
            ]),
        ATTACK
            .titled("The defending player gives the face-up pile and the other stays in exile")
            .actions(&[
                ME.attacks_with(TOYMAKER),
                Resolve,
                ME.picks_up_to(ISLAND),
                ME.done_picking(),
                THEM.chooses_number(1),
                ME.has_cards(Zone::Hand, 2),
                ME.has_cards(Zone::Exile, 1),
            ]),
        ATTACK
            .titled("The Toymaker's face-down pile may be empty")
            .actions(&[
                ME.attacks_with(TOYMAKER),
                Resolve,
                ME.done_picking(),
                THEM.chooses_number(0),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Exile, 3),
            ]),
        Scenario::new("The Toymaker separates the two cards of a short library")
            .battlefield(P0, &[TOYMAKER])
            .library(P0, &[ISLAND, SWAMP])
            .actions(&[
                ME.attacks_with(TOYMAKER),
                Resolve,
                ME.picks_up_to(ISLAND),
                ME.done_picking(),
                THEM.chooses_number(1),
                ME.has(Zone::Hand, SWAMP, 1),
                ME.has_cards(Zone::Exile, 1),
            ]),
        ATTACK
            .titled("Each opponent loses 2 life for the Toymaker's own piles")
            .seats(4)
            .actions(&[
                ME.attacks_with(TOYMAKER),
                at(ME, Player(P2)),
                Resolve,
                ME.done_picking(),
                Player(P2).chooses_number(1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.life(20),
                THEM.life(18),
                Player(P2).life(16),
                Player(P3).life(18),
            ]),
        Scenario::new("The controller of an attacked planeswalker chooses the pile")
            .seats(3)
            .battlefield(P0, &[TOYMAKER])
            .battlefield(P2, &[Prop::Planeswalker])
            .library(P0, &[ISLAND, SWAMP, PLAINS, PLAINS])
            .actions(&[
                ME.attacks_with(TOYMAKER),
                ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                Resolve,
                ME.done_picking(),
                Player(P2).chooses_number(1),
                ME.has_cards(Zone::Hand, 3),
            ]),
        Scenario::new("The Toymaker counts a spell that had an opponent make piles")
            .interaction(&[FICTION])
            .battlefield(P0, &[TOYMAKER, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[FICTION])
            .library(P0, &[PLAINS; 8])
            .actions(&[
                ME.casts(FICTION),
                Resolve,
                THEM.done_picking(),
                ME.chooses_number(1),
                ME.has_cards(Zone::Hand, 5),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.life(18),
            ]),
        Scenario::new("The Toymaker counts a spell an opponent cast in their own turn")
            .interaction(&[FICTION])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[TOYMAKER])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P1, &[FICTION])
            .library(P1, &[PLAINS; 8])
            .actions(&[
                THEM.casts(FICTION),
                Resolve,
                ME.done_picking(),
                THEM.chooses_number(1),
                advance_to(2, TurnStep::End),
                Resolve,
                ME.life(20),
                THEM.life(18),
            ]),
        ATTACK
            .titled("With no guess and no pile the Toymaker takes no life")
            .actions(&[
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.life(20),
            ]),
    ];
}
