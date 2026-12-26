// Generated from the card store by `just card header`: notes go below the end marker.
//! Amplifire {2}{R}{R}
//! Creature — Elemental, 1/1
//!
//! At the beginning of your upkeep, reveal cards from the top of your library until you reveal a
//! creature card. Until your next turn, this creature's base power becomes twice that card's power
//! and its base toughness becomes twice that card's toughness. Put the revealed cards on the bottom
//! of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TWICE_POWER: Amount = Amount::Times(2, &Amount::Power(last_of_those()));
static TWICE_TOUGHNESS: Amount = Amount::Times(2, &Amount::Toughness(last_of_those()));

pub static CARD: CardDef = Printed::Amplifire
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            reveal_until(you(), Filter::Types(Types::CREATURE)),
            modify(
                this(),
                &[Modification::SetBasePt(&TWICE_POWER, &TWICE_TOUGHNESS)],
                Duration::UntilYourNextTurn,
            ),
            Effect::PutIntoLibrary {
                objects: Objects::RevealedBy(&Players::You),
                position: LibraryPosition::BottomRandom,
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Amplifire has twice the revealed creature's numbers until your next turn")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[Card::Amplifire])
            .library(
                P0,
                &[Card::Forest, Prop::GreenWhiteCreature, Card::Mountain],
            )
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                ME.pt(Card::Amplifire, 1, 1),
                Resolve,
                ME.pt(Card::Amplifire, 6, 6),
                ME.has_cards(Zone::Library, 3),
                ME.library_top(&[Card::Mountain]),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::PostcombatMain),
                ME.pt(Card::Amplifire, 6, 6),
                advance_to(5, TurnStep::Upkeep),
                ME.pt(Card::Amplifire, 1, 1),
            ]),
        Scenario::new("Amplifire dies as a 0/0 creature with no creature card in the library")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[Card::Amplifire])
            .library(P0, &[Card::Forest, Card::Mountain])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, Card::Amplifire, 1),
                ME.has_cards(Zone::Library, 2),
            ]),
    ];
}
