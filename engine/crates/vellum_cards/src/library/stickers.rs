//! Stickers and tickets (see [CR 123.1]): putting a sticker on an object, its ticket cost, and the
//! stickers that go along as the object changes zones.
//!
//! [CR 123.1]: https://yawgatog.com/resources/magic-rules/#R1231

use vellum_card::{CounterKind, ManaColor, SheetId};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ROBOT: &str = names::TICKETOMATON;
const DANCER: &str = names::PROFICIENT_PYRODANCER;
const BEARS: &str = props::GREEN_CREATURE.card;
/// A creature that costs {0}: with it in hand, the game does not pass for its player.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const GOBLIN: &str = names::GOBLIN;
const SPLASH: &str = names::MAKE_A_SPLASH;
const SHIP: &str = names::ROCKETSHIP;
/// The Rocketship's crew ability, after its two triggers.
const CREW: u8 = 2;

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
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (DANCER, ART_STICKERS),
    (ROBOT, TICKETS),
    (GOBLIN, VOWELS),
    (SPLASH, LETTERS),
    (SHIP, INITIALS),
];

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

/// "Wrinkly", "Monkey" and "Shenanigans", which has three vowels in four places, then "Unassuming",
/// "Gelatinous" and "Serpent", then "Sassy", "Gremlin" and "Blood".
const WORDS: &[SheetId] = &[SheetId::new(31), SheetId::new(36), SheetId::new(34)];

pub const VOWELS: &[Scenario] = &[
    Scenario::new("a vowel that is on the sticker twice makes one mana, and Y is a vowel")
        .hand(P0, &[GOBLIN, THOPTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .sticker_sheets(P0, WORDS)
        .actions(&[
            ME.casts(GOBLIN),
            Resolve,
            Resolve,
            ME.puts_sticker(0, 2),
            ME.puts_words_after(0),
            ME.mana(ManaColor::Red, 3),
        ]),
    Scenario::new("Monkey has the three vowels O, E and Y")
        .hand(P0, &[GOBLIN, THOPTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .sticker_sheets(P0, WORDS)
        .actions(&[
            ME.casts(GOBLIN),
            Resolve,
            Resolve,
            ME.puts_sticker(0, 1),
            ME.puts_words_after(1),
            ME.mana(ManaColor::Red, 3),
        ]),
    Scenario::new("a declined name sticker makes no mana")
        .hand(P0, &[GOBLIN, THOPTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .sticker_sheets(P0, WORDS)
        .actions(&[
            ME.casts(GOBLIN),
            Resolve,
            Resolve,
            ME.puts_no_sticker(),
            ME.mana(ManaColor::Red, 0),
        ]),
];

pub const LETTERS: &[Scenario] = &[
    Scenario::new("a sticker with two U's lets Make a _____ Splash tap two creatures")
        .hand(P0, &[SPLASH])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS, BEARS, BEARS])
        .sticker_sheets(P0, WORDS)
        .actions(&[
            ME.casts(SPLASH),
            Resolve,
            Resolve,
            ME.puts_sticker(1, 0),
            ME.puts_words_after(2),
            // Which of three alike creatures is no question.
            ME.target_count(2),
            Resolve,
            THEM.tapped(BEARS, 2),
        ]),
    Scenario::new("a sticker on another permanent does not trigger Make a _____ Splash")
        .interaction(&[ROBOT])
        .hand(P0, &[ROBOT, ROBOT, THOPTER])
        .battlefield(
            P0,
            &[
                SPLASH, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .sticker_sheets(P0, WORDS)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(SPLASH),
            ME.puts_sticker(1, 0),
            ME.puts_words_after(0),
            ME.target_count(0),
            Resolve,
            // The enchantment could tap a creature now, if it triggered.
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(ROBOT),
            ME.puts_sticker(1, 1),
            ME.puts_words_after(1),
            stack(0),
        ]),
];

pub const INITIALS: &[Scenario] = &[
    Scenario::new("the Rocketship takes two name stickers as it enters")
        .hand(P0, &[SHIP])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
        .sticker_sheets(P0, WORDS)
        .actions(&[
            ME.casts(SHIP),
            Resolve,
            Resolve,
            ME.puts_sticker(1, 1),
            ME.puts_words_after(0),
            ME.puts_sticker(2, 1),
            ME.puts_words_after(1),
            ME.has(Zone::Battlefield, SHIP, 1),
        ]),
    Scenario::new("a name sticker with another initial does not count")
        .interaction(&[ROBOT])
        .hand(P0, &[ROBOT, ROBOT])
        .battlefield(
            P0,
            &[
                SHIP, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .sticker_sheets(P0, WORDS)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(SHIP),
            ME.puts_sticker(1, 1),
            ME.puts_words_after(0),
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(SHIP),
            ME.puts_sticker(1, 2),
            ME.puts_words_after(1),
            ME.activates(SHIP, CREW),
            ME.picks(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SHIP),
            Resolve,
            ME.chooses_letter(b'G'),
            ME.pt(SHIP, 3, 4),
        ]),
];
