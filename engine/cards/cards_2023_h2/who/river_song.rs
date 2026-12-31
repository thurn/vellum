// Generated from the card store by `just card header`: notes go below the end marker.
//! River Song {1}{U}{R}
//! Legendary Creature — Human Time Lord Rogue, 2/2
//!
//! Meet in Reverse — You draw cards from the bottom of your library rather than the top.
//! Spoilers — Whenever an opponent scries, surveils, or searches their library, put a +1/+1 counter
//! on River Song. Then River Song deals damage to that player equal to its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Act, Acts};

/// A player scries, surveils or searches a library they own.
const EXAMINES_LIBRARY: Acts = Acts::of(Act::Scry)
    .or(Acts::of(Act::Surveil))
    .or(Acts::of(Act::SearchOwnLibrary));

pub static CARD: CardDef = Printed::RiverSong
    .abilities(&[
        Ability::replacing(&Replacement::draws_from_bottom(Players::You)),
        Ability::triggered(&Trigger::player_acts(
            Players::EachOpponent,
            EXAMINES_LIBRARY,
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            Effect::DealDamage {
                to: Recipients::Players(Players::ThatPlayer),
                amount: Amount::Power(Objects::This),
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .flavor_words(&[
        FlavorWord::new(0, "Meet in Reverse"),
        FlavorWord::new(1, "Spoilers"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RIVER: &str = Card::RiverSong;
    const OPT: &str = Card::Opt;
    const CONSIDER: &str = Card::Consider;
    const GROWTH: &str = Card::RampantGrowth;

    /// River Song waits on the other player's side while a player casts spells.
    const WATCHED: Scenario = Scenario::setup().battlefield(P1, &[RIVER]).library(
        P0,
        &[Card::Plains, Card::Swamp, Card::Forest, Card::Mountain],
    );

    pub const SCENARIOS: &[Scenario] = &[
        WATCHED
            .titled("River Song grows and deals 3 damage to an opponent who scries")
            .interaction(&[OPT])
            .battlefield(P0, &[Card::Island])
            .hand(P0, &[OPT])
            .actions(&[
                ME.casts(OPT),
                Resolve,
                ME.done_picking(),
                stack(1),
                Resolve,
                THEM.pt(RIVER, 3, 3),
                ME.life(17),
            ]),
        WATCHED
            .titled("River Song grows and deals 3 damage to an opponent who surveils")
            .interaction(&[CONSIDER])
            .battlefield(P0, &[Card::Island])
            .hand(P0, &[CONSIDER])
            .actions(&[
                ME.casts(CONSIDER),
                Resolve,
                ME.done_picking(),
                stack(1),
                Resolve,
                THEM.pt(RIVER, 3, 3),
                ME.life(17),
            ]),
        WATCHED
            .titled("River Song grows and deals 3 damage to an opponent who searches their library")
            .interaction(&[GROWTH])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .hand(P0, &[GROWTH])
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                ME.picks_up_to(Card::Plains),
                stack(1),
                Resolve,
                THEM.pt(RIVER, 3, 3),
                ME.life(17),
            ]),
        Scenario::new("River Song draws Radical Idea's card from the bottom of the library")
            .interaction(&[
                Card::HealingSalve,
                Card::GiantGrowth,
                Card::Shock,
                Card::RadicalIdea,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::Island, Card::RiverSong])
            .hand(P0, &[Card::RadicalIdea])
            .library(P0, &[Card::Shock, Card::GiantGrowth, Card::HealingSalve])
            .actions(&[
                Action::cast(P0, Card::RadicalIdea),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::RadicalIdea),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(Card::HealingSalve),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Library,
                    card: Some(Card::Shock),
                    count: 1,
                }),
            ]),
    ];
}
