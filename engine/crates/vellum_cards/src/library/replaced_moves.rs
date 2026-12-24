//! Replacements of how a permanent enters that count other creatures, of a discard an opponent
//! causes, and of the combat damage one creature deals and is dealt
//! ([CR 614](https://yawgatog.com/resources/magic-rules/#R614)).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BANNER: &str = names::BANNER_OF_KINSHIP;
const FOG_BANK: &str = names::FOG_BANK;
const ZEGANA: &str = names::PRIME_SPEAKER_ZEGANA;
const LIEGE: &str = names::WILT_LEAF_LIEGE;
const GOBLIN: &str = names::RAGING_GOBLIN;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;

/// "As this artifact enters, choose a creature type. This artifact enters with a fellowship
/// counter on it for each creature you control of the chosen type."
pub const CHOSEN_TYPE_COUNTERS: &[Scenario] = &[
    Scenario::new("the counters count your creatures of the type just chosen")
        .interaction(&[GOBLIN])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, GOBLIN, GOBLIN, BEARS,
            ],
        )
        .battlefield(P1, &[GOBLIN])
        .hand(P0, &[BANNER])
        .actions(&[
            ME.casts(BANNER),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.counters(BANNER, CounterKind::Fellowship, 2),
            ME.pt(GOBLIN, 3, 3),
            ME.pt(BEARS, 2, 2),
            THEM.pt(GOBLIN, 1, 1),
        ]),
    Scenario::new("a type of which you control no creature gives no counters")
        .interaction(&[GOBLIN])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
        .battlefield(P1, &[GOBLIN])
        .hand(P0, &[BANNER])
        .actions(&[
            ME.casts(BANNER),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.counters(BANNER, CounterKind::Fellowship, 0),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("a replacement of counters doubles those the count gives")
        .interaction(&[GOBLIN, names::DOUBLING_SEASON])
        .battlefield(
            P0,
            &[
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                GOBLIN,
                names::DOUBLING_SEASON,
            ],
        )
        .hand(P0, &[BANNER])
        .actions(&[
            ME.casts(BANNER),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.counters(BANNER, CounterKind::Fellowship, 2),
            ME.pt(GOBLIN, 3, 3),
        ]),
];

/// "Prevent all combat damage that would be dealt to and dealt by this creature." The Geist is a
/// 3/1 and the Fog Bank with a counter a 1/3, so each would destroy the other.
pub const NO_COMBAT_DAMAGE: &[Scenario] = &[
    Scenario::new("a blocker that deals and is dealt no combat damage")
        .battlefield(P0, &[FLIER])
        .permanents(
            P1,
            &[Permanent::new(FOG_BANK).counters(CounterKind::PlusOne, 1)],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            THEM.chooses(DecisionKind::Blocker, FOG_BANK),
            advance_to(1, TurnStep::EndOfCombat),
            ME.controls(FLIER, 1),
            THEM.controls(FOG_BANK, 1),
            THEM.life(20),
        ]),
    Scenario::new("damage that is not combat damage is dealt to it")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .battlefield(P1, &[FOG_BANK])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(FOG_BANK),
            Resolve,
            THEM.controls(FOG_BANK, 0),
        ]),
];

/// "Enters with X +1/+1 counters on it, where X is the greatest power among other creatures you
/// control", and "draw cards equal to its power".
pub const GREATEST_POWER_COUNTERS: &[Scenario] = &[
    Scenario::new("the greatest power among your other creatures gives the counters")
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, WOLF, BEARS],
        )
        .battlefield(P1, &[names::GURMAG_ANGLER])
        .interaction(&[names::GURMAG_ANGLER])
        .hand(P0, &[ZEGANA])
        .library(P0, &[ISLAND; 6])
        .actions(&[
            ME.casts(ZEGANA),
            Resolve,
            ME.counters(ZEGANA, CounterKind::PlusOne, 3),
            ME.pt(ZEGANA, 4, 4),
            Resolve,
            ME.has_cards(Zone::Hand, 4),
        ]),
    Scenario::new("with no other creature it enters with no counter")
        .battlefield(P0, &[FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[WOLF])
        .hand(P0, &[ZEGANA])
        .library(P0, &[ISLAND; 6])
        .actions(&[
            ME.casts(ZEGANA),
            Resolve,
            ME.pt(ZEGANA, 1, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "If a spell or ability an opponent controls causes you to discard this card, put it onto the
/// battlefield instead of putting it into your graveyard."
pub const DISCARDED_BY_OPPONENT: &[Scenario] = &[
    Scenario::new("an opponent's spell that has you discard two Lieges puts both down")
        .interaction(&[names::MIND_ROT])
        .hand(P0, &[LIEGE, LIEGE])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P1, &[names::MIND_ROT])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::MIND_ROT),
            THEM.targets_player(ME),
            Resolve,
            ME.controls(LIEGE, 2),
            // Each is green and white, so each gives the other +2/+2.
            ME.pt(LIEGE, 6, 6),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("all the cards are chosen before any Liege enters")
        .interaction(&[names::MIND_ROT])
        .hand(P0, &[LIEGE, LIEGE, ISLAND])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P1, &[names::MIND_ROT])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::MIND_ROT),
            THEM.targets_player(ME),
            Resolve,
            ME.picks(LIEGE),
            ME.controls(LIEGE, 0),
            ME.picks(LIEGE),
            ME.controls(LIEGE, 2),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("a random discard an opponent causes puts it down too")
        .interaction(&[names::HYMN_TO_TOURACH])
        .hand(P0, &[LIEGE, LIEGE])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[names::HYMN_TO_TOURACH])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::HYMN_TO_TOURACH),
            THEM.targets_player(ME),
            Resolve,
            ME.controls(LIEGE, 2),
        ]),
    Scenario::new("a card the opponent chooses is one they cause you to discard")
        .interaction(&[names::THOUGHTSEIZE])
        .hand(P0, &[LIEGE])
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.controls(LIEGE, 1),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("the card is still discarded, so an opponent's Megrim triggers")
        .interaction(&[names::MIND_ROT, names::MEGRIM])
        .hand(P0, &[LIEGE])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, names::MEGRIM])
        .hand(P1, &[names::MIND_ROT])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::MIND_ROT),
            THEM.targets_player(ME),
            Resolve,
            ME.controls(LIEGE, 1),
            stack(1),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("a card that no longer goes to a graveyard is not exiled instead")
        .interaction(&[names::MIND_ROT, names::REST_IN_PEACE])
        .hand(P0, &[LIEGE])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, names::REST_IN_PEACE])
        .hand(P1, &[names::MIND_ROT])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::MIND_ROT),
            THEM.targets_player(ME),
            Resolve,
            ME.controls(LIEGE, 1),
            ME.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("a discard paid to an opponent's ward ability is caused by it")
        .interaction(&[names::SUNSET_SABOTEUR, names::LIGHTNING_BOLT])
        .hand(P0, &[LIEGE, names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN])
        .battlefield(P1, &[names::SUNSET_SABOTEUR])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(names::SUNSET_SABOTEUR),
            Resolve,
            ME.yes(),
            ME.controls(LIEGE, 1),
            Resolve,
            THEM.controls(names::SUNSET_SABOTEUR, 0),
        ]),
    Scenario::new("a discard that pays for your own spell puts it into your graveyard")
        .interaction(&[names::THRILL_OF_POSSIBILITY])
        .hand(P0, &[LIEGE, names::THRILL_OF_POSSIBILITY])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::THRILL_OF_POSSIBILITY),
            Resolve,
            ME.controls(LIEGE, 0),
            ME.has(Zone::Graveyard, LIEGE, 1),
        ]),
    Scenario::new("your own spell that has you discard puts it into your graveyard")
        .interaction(&[names::MIND_ROT])
        .hand(P0, &[LIEGE, names::MIND_ROT])
        .battlefield(P0, &[SWAMP; 3])
        .actions(&[
            ME.casts(names::MIND_ROT),
            ME.targets_player(ME),
            Resolve,
            ME.controls(LIEGE, 0),
            ME.has(Zone::Graveyard, LIEGE, 1),
        ]),
    Scenario::new("an effect that exiles what was not cast exiles it from the hand")
        .interaction(&[names::MIND_ROT, names::CONTAINMENT_PRIEST])
        .hand(P0, &[LIEGE])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, names::CONTAINMENT_PRIEST])
        .hand(P1, &[names::MIND_ROT])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::MIND_ROT),
            THEM.targets_player(ME),
            Resolve,
            ME.controls(LIEGE, 0),
            ME.has(Zone::Exile, LIEGE, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BANNER, CHOSEN_TYPE_COUNTERS),
    (FOG_BANK, NO_COMBAT_DAMAGE),
    (ZEGANA, GREATEST_POWER_COUNTERS),
    (LIEGE, DISCARDED_BY_OPPONENT),
];
