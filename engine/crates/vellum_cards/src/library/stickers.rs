//! Stickers and tickets (see [CR 123.1]): putting a sticker on an object, its ticket cost, and the
//! stickers that go along as the object changes zones.
//!
//! [CR 123.1]: https://yawgatog.com/resources/magic-rules/#R1231

use vellum_card::{CounterKind, SheetId};
use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve};

use crate::{names, props};

const ROBOT: &str = names::TICKETOMATON;
const DANCER: &str = names::PROFICIENT_PYRODANCER;
const BEARS: &str = props::GREEN_CREATURE.card;
const MOUNTAIN: &str = names::MOUNTAIN;

/// "Eldrazi Guacamole Tightrope": its powers and toughnesses are 1/4 for two tickets and 5/3 for
/// three.
const FIRST: &[SheetId] = &[SheetId::new(1)];
/// The place of the first picture among a sheet's stickers.
const ART: u8 = 3;
/// The places of the powers and toughnesses.
const SIZES: [u8; 2] = [8, 9];

const fn tickets(count: u8) -> Counters {
    Counters {
        kind: CounterKind::Ticket,
        count,
    }
}

/// The cards these scenarios are about.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[(DANCER, ART_STICKERS), (ROBOT, TICKETS)];

pub const ART_STICKERS: &[Scenario] =
    &[
        Scenario::new("an art sticker is free and marks its creature for the Pyrodancer's ability")
            .hand(P0, &[DANCER])
            .battlefield(
                P0,
                &[
                    BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .sticker_sheets(P0, FIRST)
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, ART),
                ME.activates(DANCER, 1),
                Resolve,
                ME.pt(BEARS, 4, 2),
            ]),
    ];

pub const TICKETS: &[Scenario] = &[
    Scenario::new("a power and toughness sticker is paid for with tickets and sets both")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, FIRST)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SIZES[1]),
            ME.pt(BEARS, 5, 3),
            ME.player_counters(CounterKind::Ticket, 0),
        ]),
    Scenario::new("a second Ticketomaton places another art sticker while one is used")
        .hand(P0, &[ROBOT, ROBOT])
        .battlefield(
            P0,
            &[
                BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .sticker_sheets(P0, FIRST)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, ART),
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, ART + 1),
            ME.player_counters(CounterKind::Ticket, 2),
        ]),
    Scenario::new("a player with no sheets gets the ticket and is asked nothing")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.player_counters(CounterKind::Ticket, 1),
            ME.has(Zone::Battlefield, ROBOT, 1),
        ]),
];
