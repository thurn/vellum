//! What follows from completing a dungeon ([CR 309.7]): "A player completes a dungeon as that
//! dungeon card is removed from the game." Abilities trigger on it
//! ([`vellum_card::Act::CompletesDungeon`]) and count it
//! ([`vellum_card::Amount::CompletedDungeonsDistinct`]). And what changes the way there: room
//! abilities that trigger again ([`vellum_card::TriggerSources::DungeonRoomsYouOwn`]) and a limit on
//! ventures ([`vellum_card::Governed::VentureCap`]). Acererak the Archlich ventures each time it is
//! cast and returns to its owner's hand, so four casts complete Lost Mine of Phandelver.
//!
//! [CR 309.7]: https://yawgatog.com/resources/magic-rules/#R3097

use vellum_card::TurnStep;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ACERERAK: &str = names::ACERERAK_THE_ARCHLICH;
const CRAWLER: &str = names::DUNGEON_CRAWLER;
const DROP: &str = names::PRECIPITOUS_DROP;
const ELLYWICK: &str = names::ELLYWICK_TUMBLESTRUM;
const GARGOYLE: &str = names::CLOISTER_GARGOYLE;
const HAMA: &str = names::HAMA_PASHAR_RUIN_SEEKER;
const NADAAR: &str = names::NADAAR_SELFLESS_PALADIN;
const SENTRY: &str = names::KEEN_EARED_SENTRY;
const STALKER: &str = names::GLOOM_STALKER;
const VARIS: &str = names::VARIS_SILVERYMOON_RANGER;

const ISAMARU: &str = names::ISAMARU_HOUND_OF_KONDA;
const ISLAND: &str = names::ISLAND;
const MINE: &str = names::LOST_MINE_OF_PHANDELVER;
const SWAMP: &str = names::SWAMP;
const TOMB: &str = names::TOMB_OF_ANNIHILATION;
const VANILLA: &str = props::VANILLA.card;

const CAST: Action = ME.casts(ACERERAK);

/// `ME` chooses the dungeon or the room with this name.
const fn choose(name: &'static str) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Named { name })
}

/// "Whenever you cast a creature or planeswalker spell, venture into the dungeon. This ability
/// triggers only once each turn. Whenever you complete a dungeon, create a 2/2 green Wolf creature
/// token."
const WOLVES: &[Scenario] =
    &[
        Scenario::new("Varis ventures once in the turn and makes a Wolf for the dungeon completed")
            .interaction(&[ACERERAK])
            .battlefield(P0, &[SWAMP; 9])
            .permanents(P0, &[Permanent::new(VARIS)])
            .hand(P0, &[ACERERAK])
            .library(P0, &[ISLAND; 5])
            .actions(&[
                // Varis's ability resolves before the spell that triggered it.
                CAST,
                Resolve,
                choose(MINE),
                Resolve,
                ME.done_picking(),
                Resolve,
                Resolve,
                choose("Mine Tunnels"),
                Resolve,
                CAST,
                Resolve,
                Resolve,
                choose("Dark Pool"),
                Resolve,
                CAST,
                Resolve,
                Resolve,
                ME.controls("Wolf Token", 0),
                Resolve,
                ME.has(Zone::Hand, ISLAND, 1),
                stack(1),
                Resolve,
                ME.token_pt("Wolf Token", 2, 2),
                stack(0),
            ]),
    ];

/// "Whenever you complete a dungeon, you may return this card from your graveyard to your hand."
const CRAWLING: &[Scenario] = &[Scenario::new(
    "Dungeon Crawler returns from its owner's graveyard as they complete a dungeon",
)
.interaction(&[ACERERAK])
.battlefield(P0, &[SWAMP; 12])
.hand(P0, &[ACERERAK])
.graveyard(P0, &[CRAWLER])
.graveyard(P1, &[CRAWLER])
.library(P0, &[ISLAND; 5])
.actions(&[
    CAST,
    Resolve,
    Resolve,
    choose(MINE),
    Resolve,
    ME.done_picking(),
    CAST,
    Resolve,
    Resolve,
    choose("Mine Tunnels"),
    Resolve,
    CAST,
    Resolve,
    Resolve,
    choose("Dark Pool"),
    Resolve,
    CAST,
    Resolve,
    Resolve,
    Resolve,
    stack(1),
    Resolve,
    ME.yes(),
    ME.has(Zone::Hand, CRAWLER, 1),
    THEM.has(Zone::Graveyard, CRAWLER, 1),
])];

/// "Room abilities of dungeons you own trigger an additional time."
const AGAIN: &[Scenario] = &[
    Scenario::new("Hama Pashar has Trapped Entry trigger twice for its controller")
        .interaction(&[ACERERAK])
        .battlefield(P0, &[HAMA, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[ACERERAK])
        .actions(&[
            CAST,
            Resolve,
            Resolve,
            choose(TOMB),
            stack(2),
            Resolve,
            Resolve,
            ME.life(18),
            THEM.life(18),
        ]),
    Scenario::new("Hama Pashar does nothing for the rooms of an opponent's dungeon")
        .interaction(&[ACERERAK])
        .battlefield(P0, &[SWAMP; 3])
        .battlefield(P1, &[HAMA])
        .hand(P0, &[ACERERAK])
        .actions(&[
            CAST,
            Resolve,
            Resolve,
            choose(TOMB),
            stack(1),
            Resolve,
            ME.life(19),
            THEM.life(19),
        ]),
];

/// "Each opponent can't venture into the dungeon more than once each turn."
const ONCE: &[Scenario] = &[
    Scenario::new("Keen-Eared Sentry stops an opponent's second venture of the turn")
        .interaction(&[ACERERAK])
        .battlefield(P0, &[SWAMP; 6])
        .battlefield(P1, &[SENTRY])
        .hand(P0, &[ACERERAK])
        .actions(&[
            CAST,
            Resolve,
            Resolve,
            choose(TOMB),
            Resolve,
            ME.life(19),
            CAST,
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Hand, ACERERAK, 1),
            ME.life(19),
        ]),
    Scenario::new("Keen-Eared Sentry lets its controller venture twice")
        .interaction(&[ACERERAK])
        .battlefield(P0, &[SENTRY, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[ACERERAK])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            CAST,
            Resolve,
            Resolve,
            choose(MINE),
            Resolve,
            ME.done_picking(),
            CAST,
            Resolve,
            Resolve,
            choose("Mine Tunnels"),
            Resolve,
            ME.controls("Treasure Token", 1),
        ]),
];

/// "−2: Look at the top six cards of your library. You may reveal a creature card from among them
/// and put it into your hand. If it's legendary, you gain 3 life." and "−7: You get an emblem with
/// 'Creatures you control have trample and haste and get +2/+2 for each differently named dungeon
/// you've completed.'"
const TALES: &[Scenario] = &[
    Scenario::new("Ellywick gains life for a legendary creature card")
        .battlefield(P0, &[ELLYWICK])
        .library(P0, &[ISAMARU, VANILLA, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ELLYWICK, 1),
            Resolve,
            ME.yes(),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(ISAMARU),
            ME.has(Zone::Hand, ISAMARU, 1),
            ME.life(23),
        ]),
    Scenario::new("Ellywick gains no life for a creature card that is not legendary")
        .battlefield(P0, &[ELLYWICK])
        .library(P0, &[ISAMARU, VANILLA, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ELLYWICK, 1),
            Resolve,
            ME.yes(),
            ME.picks(VANILLA),
            ME.has(Zone::Hand, VANILLA, 1),
            ME.life(20),
        ]),
    Scenario::new("Ellywick's emblem counts a dungeon completed after it was made")
        .interaction(&[ACERERAK])
        .battlefield(P0, &[SWAMP; 12])
        .permanents(
            P0,
            &[
                Permanent::new(ELLYWICK).counters(CounterKind::Loyalty, 7),
                Permanent::new(VANILLA),
            ],
        )
        .hand(P0, &[ACERERAK])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.activates(ELLYWICK, 2),
            Resolve,
            ME.pt(VANILLA, 2, 1),
            CAST,
            Resolve,
            Resolve,
            choose(MINE),
            Resolve,
            ME.done_picking(),
            CAST,
            Resolve,
            Resolve,
            choose("Mine Tunnels"),
            Resolve,
            CAST,
            Resolve,
            Resolve,
            choose("Dark Pool"),
            Resolve,
            CAST,
            Resolve,
            Resolve,
            Resolve,
            ME.pt(VANILLA, 4, 3),
        ]),
];

/// Four casts of Acererak, which complete Lost Mine of Phandelver.
const COMPLETES: [Action; 22] = [
    CAST,
    Resolve,
    Resolve,
    choose(MINE),
    Resolve,
    ME.done_picking(),
    CAST,
    Resolve,
    Resolve,
    choose("Mine Tunnels"),
    Resolve,
    CAST,
    Resolve,
    Resolve,
    choose("Dark Pool"),
    Resolve,
    THEM.life(19),
    CAST,
    Resolve,
    Resolve,
    Resolve,
    stack(0),
];

/// [`COMPLETES`], between what the three creatures are before and after.
const GROWS: [Action; 36] = {
    const BEFORE: [Action; 3] = [
        ME.pt(GARGOYLE, 0, 4),
        ME.pt(STALKER, 2, 3),
        ME.pt(NADAAR, 3, 3),
    ];
    const AFTER: [Action; 11] = [
        ME.pt(GARGOYLE, 4, 5),
        THEM.pt(GARGOYLE, 0, 4),
        ME.pt(STALKER, 3, 4),
        ME.pt(NADAAR, 3, 3),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(STALKER),
        ME.done_attacking(),
        THEM.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(1, TurnStep::PostcombatMain),
        // Double strike: 3 damage twice.
        THEM.life(13),
    ];
    let mut all = [Resolve; 36];
    let mut i = 0;
    while i < 36 {
        all[i] = if i < 3 {
            BEFORE[i]
        } else if i < 25 {
            COMPLETES[i - 3]
        } else {
            AFTER[i - 25]
        };
        i += 1;
    }
    all
};

/// "As long as you've completed a dungeon, this creature gets +3/+0 and has flying.", with the same
/// words of Gloom Stalker's double strike and Nadaar's +1/+1. Each works although the dungeon was
/// completed by another card, and none of them for a player who completed no dungeon.
const STANDING: &[Scenario] = &[Scenario::new(
    "Cloister Gargoyle, Gloom Stalker and Nadaar grow as their controller completes a dungeon",
)
.interaction(&[ACERERAK, STALKER, NADAAR])
.battlefield(P0, &[SWAMP; 12])
.permanents(
    P0,
    &[
        Permanent::new(GARGOYLE),
        Permanent::new(STALKER),
        Permanent::new(NADAAR),
    ],
)
.permanents(P1, &[Permanent::new(GARGOYLE)])
.hand(P0, &[ACERERAK])
.library(P0, &[ISLAND; 5])
.actions(&GROWS)];

/// "Enchanted creature gets -2/-2. It gets -5/-5 instead as long as you've completed a dungeon.":
/// "you" is the Aura's controller, whoever controls the creature.
const DROPS: &[Scenario] = &[Scenario::new(
    "Precipitous Drop gives -5/-5 instead once its controller completes a dungeon",
)
.interaction(&[ACERERAK, GARGOYLE])
.battlefield(P0, &[SWAMP; 12])
.permanents(P1, &[Permanent::new(GARGOYLE)])
.hand(P0, &[DROP, ACERERAK])
.library(P0, &[ISLAND; 5])
.actions(&[
    ME.casts(DROP),
    Resolve,
    Resolve,
    choose(MINE),
    Resolve,
    ME.done_picking(),
    THEM.pt(GARGOYLE, -2, 2),
    CAST,
    Resolve,
    Resolve,
    choose("Mine Tunnels"),
    Resolve,
    CAST,
    Resolve,
    Resolve,
    choose("Dark Pool"),
    Resolve,
    THEM.pt(GARGOYLE, -2, 2),
    CAST,
    Resolve,
    Resolve,
    Resolve,
    THEM.has(Zone::Graveyard, GARGOYLE, 1),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CRAWLER, CRAWLING),
    (DROP, DROPS),
    (ELLYWICK, TALES),
    (GARGOYLE, STANDING),
    (HAMA, AGAIN),
    (SENTRY, ONCE),
    (VARIS, WOLVES),
];
