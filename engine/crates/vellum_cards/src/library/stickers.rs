//! Stickers and tickets (see [CR 123.1]): putting a sticker on an object, its ticket cost, and the
//! stickers that go along as the object changes zones.
//!
//! [CR 123.1]: https://yawgatog.com/resources/magic-rules/#R1231

use vellum_card::{Castings, CounterKind, FaceIx, ManaColor, SheetId, Subtype};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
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
const FIGHT: &str = names::FIGHT_THE_FIGHT;
const VOYAGE: &str = names::LAST_VOYAGE_OF_THE;
/// The Rocketship's crew ability, after its two triggers.
const CREW: u8 = 2;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;
const CHAMELEON: &str = names::CLANDESTINE_CHAMELEON;
const PINS: &str = names::PIN_COLLECTION;
const AMBASSADOR: &str = names::AMBASSADOR_BLORPITYBLORPBOOP;
const ROXI: &str = names::ROXI_PUBLICIST_TO_THE_STARS;
const BOLT: &str = names::LIGHTNING_BOLT;

/// Player 0 casts Ticketomaton from their graveyard by paying the 2 life that its sticker asks.
const RECAST: Action = Action::Cast {
    player: P0,
    card: ROBOT,
    face: FaceIx::FRONT,
    costs: Castings::NONE.with_added_way(0),
};
const UNSUMMON: &str = names::UNSUMMON;

/// "Eldrazi Guacamole Tightrope": its powers and toughnesses are 1/4 for two tickets and 5/3 for
/// three.
const FIRST: &[SheetId] = &[SheetId::new(1)];
/// "Urza's Dark Cannonball": its abilities are "Exalted, exalted" for two tickets and shadow for
/// three.
const EXALTED: &[SheetId] = &[SheetId::new(4)];
/// "Trained Blessed Mind": its abilities are "{T}: Exile target card from a graveyard" for two
/// tickets and a threshold ability for three.
const EXILES: &[SheetId] = &[SheetId::new(44)];
/// The places of the abilities.
const ABILITIES: [u8; 2] = [SheetId::FIRST_ABILITY, SheetId::FIRST_ABILITY + 1];
/// Three sheets, as many as a player has for a game. "Trendy Circus Pirate" and "Night Brushwagg
/// Ringmaster" are the others.
const THREE: &[SheetId] = &[SheetId::new(1), SheetId::new(2), SheetId::new(3)];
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
    (FIGHT, FIGHTS),
    (VOYAGE, VOYAGES),
    (CHAMELEON, SHARED_ABILITIES),
    (PINS, ABILITIES_OF_AN_EQUIPMENT),
    (AMBASSADOR, TOTAL_SIZES),
    (ROXI, DISTRIBUTED),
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
        .sticker_sheets(P0, THREE)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SIZES[1]),
            ME.pt(BEARS, 5, 3),
            ME.player_counters(CounterKind::Ticket, 0),
        ]),
    Scenario::new("Ticketomaton is cast from the graveyard by its sticker for 2 life")
        .hand(P0, &[ROBOT, BOLT])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .player_counters(P0, &[tickets(4)])
        .sticker_sheets(P0, FIRST)
        .interaction(&[BOLT])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.puts_sticker(0, SheetId::FIRST_ABILITY + 1),
            ME.casts(BOLT),
            ME.targets(ROBOT),
            Resolve,
            ME.has(Zone::Graveyard, ROBOT, 1),
            RECAST,
            Resolve,
            ME.life(18),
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
    Scenario::new("a sticker is used until its creature goes to a hand, and is then free again")
        .interaction(&[UNSUMMON])
        .hand(P0, &[ROBOT, ROBOT, UNSUMMON])
        .battlefield(
            P0,
            &[
                BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND,
            ],
        )
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, THREE)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(1, SIZES[0]),
            ME.pt(BEARS, 5, 1),
            ME.casts(UNSUMMON),
            ME.targets(BEARS),
            Resolve,
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(ROBOT),
            ME.puts_sticker(0, ART),
            ME.player_counters(CounterKind::Ticket, 1),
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

/// "Yawgmoth", which has eight letters, then "Merfolk", which has seven, and "Soul".
const LENGTHS: &[SheetId] = &[SheetId::new(35)];
const EIGHT: u8 = 0;
const SEVEN: u8 = 1;

const FIGHT_SETUP: Scenario = Scenario::setup()
    .hand(P0, &[FIGHT])
    .battlefield(P0, &[BEARS, names::FOREST, names::FOREST])
    .battlefield(P1, &[BEARS])
    .sticker_sheets(P0, LENGTHS);

pub const FIGHTS: &[Scenario] = &[
    FIGHT_SETUP
        .titled(
            "a name sticker with eight letters gives +0/+2 before the enchanted creature fights",
        )
        .actions(&[
            ME.casts(FIGHT),
            Resolve,
            Resolve,
            ME.puts_sticker(0, EIGHT),
            ME.puts_words_after(2),
            ME.target_count(1),
            ME.pt(BEARS, 2, 4),
            Resolve,
            ME.has(Zone::Battlefield, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    FIGHT_SETUP
        .titled(
            "a name sticker with seven letters gives nothing, and the enchanted creature fights",
        )
        .actions(&[
            ME.casts(FIGHT),
            Resolve,
            Resolve,
            ME.puts_sticker(0, SEVEN),
            ME.puts_words_after(2),
            ME.target_count(1),
            ME.pt(BEARS, 2, 2),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, FIGHT, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    FIGHT_SETUP
        .titled("no creature fights when no name sticker is put on the Aura")
        .actions(&[
            ME.casts(FIGHT),
            Resolve,
            Resolve,
            ME.puts_no_sticker(),
            stack(0),
            ME.pt(BEARS, 2, 2),
            THEM.has(Zone::Battlefield, BEARS, 1),
        ]),
];

const SWAMP: &str = names::SWAMP;

const VOYAGE_SETUP: Scenario = Scenario::setup()
    .hand(P0, &[VOYAGE])
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
    .graveyard(P0, &[BEARS])
    .sticker_sheets(P0, LENGTHS);

/// [`VOYAGE_SETUP`] with Disenchant and the lands for it.
const DISENCHANT_SETUP: Scenario = VOYAGE_SETUP
    .interaction(&[names::DISENCHANT])
    .hand(P0, &[VOYAGE, names::DISENCHANT])
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, PLAINS, PLAINS]);

pub const VOYAGES: &[Scenario] = &[
    VOYAGE_SETUP
        .titled("a name sticker with seven letters gives the returned creature +2/+0")
        .actions(&[
            ME.casts(VOYAGE),
            Resolve,
            ME.has_subtype(VOYAGE, Subtype::Aura, false),
            Resolve,
            ME.puts_sticker(0, SEVEN),
            ME.puts_words_after(4),
            ME.has_subtype(VOYAGE, Subtype::Aura, true),
            ME.pt(BEARS, 4, 2),
        ]),
    VOYAGE_SETUP
        .titled("a name sticker with eight letters gives the returned creature nothing")
        .actions(&[
            ME.casts(VOYAGE),
            Resolve,
            Resolve,
            ME.puts_sticker(0, EIGHT),
            ME.puts_words_after(4),
            ME.has_subtype(VOYAGE, Subtype::Aura, true),
            ME.pt(BEARS, 2, 2),
        ]),
    DISENCHANT_SETUP
        .titled("Last Voyage is an Aura without a sticker, and its creature is sacrificed as it leaves")
        .actions(&[
            ME.casts(VOYAGE),
            Resolve,
            Resolve,
            ME.puts_no_sticker(),
            ME.has_subtype(VOYAGE, Subtype::Aura, true),
            ME.pt(BEARS, 2, 2),
            ME.casts(names::DISENCHANT),
            Resolve,
            ME.has(Zone::Battlefield, BEARS, 1),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    // It is another object in the graveyard, so it gets no sticker, and its last ability triggered
    // when it enchanted nothing.
    DISENCHANT_SETUP
        .titled("Last Voyage still returns a creature after it has left the battlefield")
        .actions(&[
            ME.casts(VOYAGE),
            Resolve,
            ME.casts(names::DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, VOYAGE, 1),
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Battlefield, BEARS, 1),
            ME.pt(BEARS, 2, 2),
            ME.has(Zone::Graveyard, VOYAGE, 1),
        ]),
    // CR 702.16c: a creature with protection from black can't be enchanted by a black Aura.
    VOYAGE_SETUP
        .titled("a returned creature that Last Voyage can't enchant stays on the battlefield")
        .interaction(&[names::WHITE_KNIGHT])
        .graveyard(P0, &[names::WHITE_KNIGHT])
        .actions(&[
            ME.casts(VOYAGE),
            Resolve,
            Resolve,
            ME.puts_sticker(0, SEVEN),
            ME.puts_words_after(4),
            ME.has(Zone::Graveyard, VOYAGE, 1),
            Resolve,
            stack(0),
            ME.has(Zone::Battlefield, names::WHITE_KNIGHT, 1),
            ME.pt(names::WHITE_KNIGHT, 2, 2),
        ]),
    VOYAGE_SETUP
        .titled("Last Voyage goes to the graveyard when there is no creature card to return")
        .graveyard(P0, &[])
        .actions(&[
            ME.casts(VOYAGE),
            Resolve,
            Resolve,
            ME.puts_no_sticker(),
            ME.has(Zone::Graveyard, VOYAGE, 1),
            Resolve,
            stack(0),
        ]),
    // CR 701.21a: a player can't sacrifice a permanent they don't control.
    DISENCHANT_SETUP
        .titled("Last Voyage's controller can't sacrifice the creature while another player controls it")
        .interaction(&[names::DISENCHANT, names::ACT_OF_TREASON])
        .hand(P1, &[names::ACT_OF_TREASON])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VOYAGE),
            Resolve,
            Resolve,
            ME.puts_no_sticker(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::ACT_OF_TREASON),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.passes(),
            ME.casts(names::DISENCHANT),
            // Nobody can act, so the game does not stop before the trigger resolves too.
            Resolve,
            ME.has(Zone::Graveyard, VOYAGE, 1),
            stack(0),
            THEM.controls(BEARS, 1),
        ]),
];

/// An ability sticker gives its abilities to the object it is on (see CR 123.7), and Clandestine
/// Chameleon has them too.
pub const SHARED_ABILITIES: &[Scenario] = &[Scenario::new(
    "a sticker with two abilities gives both to its creature and to the Chameleon",
)
.hand(P0, &[CHAMELEON])
.battlefield(P0, &[BEARS, FOREST, FOREST, FOREST, FOREST])
.sticker_sheets(P0, EXALTED)
.actions(&[
    ME.casts(CHAMELEON),
    Resolve,
    Resolve,
    ME.picks_up_to(BEARS),
    ME.puts_sticker(0, ABILITIES[0]),
    ME.player_counters(CounterKind::Ticket, 0),
    ME.attacks_with(BEARS),
    ME.chooses(DecisionKind::TriggerOrder, BEARS),
    ME.chooses(DecisionKind::TriggerOrder, BEARS),
    ME.chooses(DecisionKind::TriggerOrder, CHAMELEON),
    Resolve,
    Resolve,
    Resolve,
    Resolve,
    ME.pt(BEARS, 6, 6),
])];

pub const ABILITIES_OF_AN_EQUIPMENT: &[Scenario] = &[
    Scenario::new("the equipped creature and the Pins each have the ability of a free sticker")
        .hand(P0, &[PINS])
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .graveyard(P1, &[ISLAND, MOUNTAIN])
        .sticker_sheets(P0, EXILES)
        .actions(&[
            ME.casts(PINS),
            ME.x(2),
            Resolve,
            Resolve,
            ME.puts_sticker(0, ABILITIES[0]),
            ME.activates(PINS, 2),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.activates_granted(PINS, 0),
            ME.targets(ISLAND),
            Resolve,
            ME.activates_granted(BEARS, 0),
            Resolve,
            THEM.has(Zone::Exile, ISLAND, 1),
            THEM.has(Zone::Exile, MOUNTAIN, 1),
        ]),
    Scenario::new("no ability sticker costs so little that the Pins could get it for X of 0")
        .hand(P0, &[PINS])
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, PLAINS])
        .player_counters(P0, &[tickets(5)])
        .sticker_sheets(P0, EXILES)
        .actions(&[
            ME.casts(PINS),
            ME.x(0),
            Resolve,
            Resolve,
            ME.player_counters(CounterKind::Ticket, 5),
            ME.can_activate(PINS, true),
        ]),
];

pub const TOTAL_SIZES: &[Scenario] = &[Scenario::new(
    "the Ambassador's base power and toughness become the total of both stickers on one creature",
)
.interaction(&[ROBOT])
.hand(P0, &[AMBASSADOR, ROBOT])
.battlefield(
    P0,
    &[
        BEARS, FOREST, FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, ISLAND,
    ],
)
.player_counters(P0, &[tickets(1)])
.sticker_sheets(P0, FIRST)
.actions(&[
    ME.casts(ROBOT),
    Resolve,
    Resolve,
    ME.picks_up_to(BEARS),
    ME.puts_sticker(0, SIZES[0]),
    ME.casts(AMBASSADOR),
    Resolve,
    Resolve,
    ME.picks_up_to(BEARS),
    ME.puts_sticker(0, SIZES[1]),
    ME.pt(BEARS, 5, 3),
    advance_to(1, TurnStep::BeginningOfCombat),
    Resolve,
    ME.yes(),
    ME.pt(AMBASSADOR, 6, 7),
])];

pub const DISTRIBUTED: &[Scenario] = &[
    Scenario::new("two art stickers on one permanent make Roxi's power 1")
        .hand(P0, &[ROXI])
        .battlefield(P0, &[BEARS, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .sticker_sheets(P0, FIRST)
        .actions(&[
            ME.casts(ROXI),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, ART),
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, ART + 1),
            ME.pt(ROXI, 1, 4),
        ]),
    Scenario::new("an art sticker on each of two permanents makes Roxi's power 2")
        .hand(P0, &[ROXI])
        .battlefield(P0, &[BEARS, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .sticker_sheets(P0, FIRST)
        .actions(&[
            ME.casts(ROXI),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, ART),
            ME.picks_up_to(ROXI),
            ME.puts_sticker(0, ART + 1),
            ME.pt(ROXI, 2, 4),
        ]),
];
