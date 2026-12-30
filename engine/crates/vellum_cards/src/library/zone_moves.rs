//! What changed zones earlier in the turn, counted by a filter ([`vellum_card::Tally::ZoneMoves`])
//! or found in a graveyard ([`vellum_card::Filter::PutIntoGraveyardThisTurn`]) ([CR 608.2i]):
//! "Some effects look back in time and require information about previous game states and actions
//! rather than considering the current game state." A creature that died counts for its owner or
//! for its controller, a token among them where the text doesn't leave it out, and a card milled is
//! not one put into a graveyard from the battlefield.
//!
//! [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const CALLER: &str = names::CALLER_OF_THE_CLAW;
const ZUBERA: &str = names::EMBER_FIST_ZUBERA;
const BARRIN: &str = names::BARRIN_TOLARIAN_ARCHMAGE;
const CRAWLER: &str = names::GLEANCRAWLER;

const BOLT: &str = names::LIGHTNING_BOLT;
const JOVEN: &str = names::JOVEN_AND_CHANDLER;
const STEEL: &str = names::SCULPTING_STEEL;
const ICY: &str = names::ICY_MANIPULATOR;
const SHATTER: &str = names::SHATTER;
const GRIM_FEAST: &str = names::GRIM_FEAST;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const MURDER: &str = names::MURDER;
/// "Target player mills two cards." {U}.
const SCOUR: &str = names::THOUGHT_SCOUR;
const GROWN_BEARS: &[Permanent] = &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 2)];
/// "Create two 1/1 red Goblin creature tokens."
const FODDER: &str = names::DRAGON_FODDER;
/// "Enchant creature. You control enchanted creature."
const THEFT: &str = names::CONTROL_MAGIC;
/// "Mill two cards, then draw a card."
const MILL: &str = names::MENTAL_NOTE;
/// "Return target creature to its owner's hand."
const BOUNCE: &str = names::UNSUMMON;
/// "Pyroclasm deals 2 damage to each creature."
const SWEEP: &str = names::PYROCLASM;
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 2/1 Elk.
const ELK: &str = props::VANILLA.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const GOBLIN: &str = "Goblin Token";
const BEAR: &str = "Bear Token";

const FOREST: &str = names::FOREST;
/// "Return up to four target creature cards in your graveyard that were put there from the
/// battlefield this turn to the battlefield." {1}{W}.
const CONTINUE: &str = names::CARD_CONTINUE;
/// "Return target creature card from your graveyard to your hand." {B}.
const RAISE: &str = names::RAISE_DEAD;
/// "Draw two cards, then discard two cards." {U}.
const STUDY: &str = names::CAREFUL_STUDY;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Player 0 casts Lightning Bolt on the creature, which dies.
const fn kills(creature: &'static str) -> [Action; 3] {
    [ME.casts(BOLT), ME.targets(creature), Resolve]
}

const KILLS_BEARS: [Action; 3] = kills(BEARS);
const KILLS_ELK: [Action; 3] = kills(ELK);
const KILLS_GOBLIN: [Action; 3] = kills(GOBLIN);

/// "For each nontoken creature put into your graveyard from the battlefield this turn": whose
/// graveyard it is says which creatures count, and not who controlled them.
const INTO_YOUR_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Caller of the Claw counts your nontoken creature and no token or opponent's")
        .interaction(&[BOLT, FODDER])
        .battlefield(
            P0,
            &[
                BEARS, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[ELK])
        .hand(P0, &[CALLER, FODDER, BOLT, BOLT, BOLT])
        .actions(&[
            ME.casts(FODDER),
            Resolve,
            KILLS_BEARS[0],
            KILLS_BEARS[1],
            KILLS_BEARS[2],
            KILLS_ELK[0],
            KILLS_ELK[1],
            KILLS_ELK[2],
            KILLS_GOBLIN[0],
            KILLS_GOBLIN[1],
            KILLS_GOBLIN[2],
            ME.casts(CALLER),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(BEAR, 1),
        ]),
    Scenario::new("A stolen creature goes to its owner's graveyard and not to Caller's")
        .interaction(&[BOLT, THEFT])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[CALLER, THEFT, BOLT])
        .actions(&[
            ME.casts(THEFT),
            Resolve,
            ME.controls(BEARS, 1),
            KILLS_BEARS[0],
            KILLS_BEARS[1],
            KILLS_BEARS[2],
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.casts(CALLER),
            Resolve,
            Resolve,
            ME.controls(BEAR, 0),
        ]),
    Scenario::new("Caller of the Claw counts no creature card that was milled")
        .interaction(&[MILL])
        .battlefield(P0, &[FOREST, FOREST, FOREST, ISLAND])
        .hand(P0, &[CALLER, MILL])
        .library(P0, &[BEARS, WOLF, ISLAND, ISLAND])
        .actions(&[
            ME.casts(MILL),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.casts(CALLER),
            Resolve,
            Resolve,
            ME.controls(BEAR, 0),
        ]),
];

/// "The number of Zubera that died this turn": of every player, each Zubera itself among them.
const ZUBERA_THAT_DIED: &[Scenario] =
    &[
        Scenario::new("Two Zubera that die together each count both and no other creature")
            .interaction(&[SWEEP])
            .battlefield(P0, &[ZUBERA, BEARS, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[ZUBERA, ELK])
            .hand(P0, &[SWEEP])
            .actions(&[
                ME.casts(SWEEP),
                Resolve,
                ME.targets_player(THEM),
                THEM.targets_player(ME),
                stack(2),
                Resolve,
                Resolve,
                THEM.life(18),
                ME.life(18),
            ]),
    ];

/// "If a permanent was put into your hand from the battlefield this turn".
const INTO_YOUR_HAND: &[Scenario] = &[
    Scenario::new("Barrin draws one card though two permanents returned before it entered")
        .interaction(&[BOUNCE])
        .battlefield(P0, &[BEARS, ELK, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[BARRIN, BOUNCE, BOUNCE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(BOUNCE),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BOUNCE),
            Resolve,
            ME.casts(BARRIN),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            ME.has_cards(Zone::Hand, 2),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Barrin counts a token that was returned to your hand")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[BOUNCE, FODDER])
        .battlefield(P0, &[BARRIN, ISLAND, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FODDER, BOUNCE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(FODDER),
            Resolve,
            ME.casts(BOUNCE),
            ME.targets(GOBLIN),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Barrin counts no permanent returned to an opponent's hand and none that died")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[BOUNCE, BOLT])
        .battlefield(P0, &[BARRIN, BEARS, ISLAND, MOUNTAIN])
        .battlefield(P1, &[ELK])
        .hand(P0, &[BOUNCE, BOLT])
        .actions(&[
            ME.casts(BOUNCE),
            ME.targets(ELK),
            Resolve,
            KILLS_BEARS[0],
            KILLS_BEARS[1],
            KILLS_BEARS[2],
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
];

/// "All creature cards in your graveyard that were put there from the battlefield this turn".
const PUT_THERE_FROM_THE_BATTLEFIELD: &[Scenario] = &[
    Scenario::new("Gleancrawler returns the creature that died and leaves the one milled")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[BOLT, MILL])
        .battlefield(P0, &[CRAWLER, BEARS, ISLAND, MOUNTAIN])
        .graveyard(P0, &[ELK])
        .hand(P0, &[BOLT, MILL])
        .library(P0, &[WOLF, ISLAND, ISLAND, ISLAND])
        .actions(&[
            KILLS_BEARS[0],
            KILLS_BEARS[1],
            KILLS_BEARS[2],
            ME.casts(MILL),
            Resolve,
            ME.has(Zone::Graveyard, WOLF, 1),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, WOLF, 1),
            ME.has(Zone::Graveyard, ELK, 1),
        ]),
    Scenario::new("Gleancrawler returns a creature that died before it entered")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                BEARS, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, CRAWLER])
        .actions(&[
            KILLS_BEARS[0],
            KILLS_BEARS[1],
            KILLS_BEARS[2],
            ME.casts(CRAWLER),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
        ]),
];

/// "Up to four target creature cards in your graveyard that were put there from the battlefield
/// this turn": which card is a legal target.
const DIED_THIS_TURN: &[Scenario] = &[
    Scenario::new("Continue? returns the creature that died and can't target the one that didn't")
        .interaction(&[BOLT])
        .battlefield(P0, &[BEARS, MOUNTAIN, PLAINS, PLAINS])
        .graveyard(P0, &[ELK])
        .hand(P0, &[BOLT, CONTINUE])
        .actions(&[
            KILLS_BEARS[0],
            KILLS_BEARS[1],
            KILLS_BEARS[2],
            ME.casts(CONTINUE),
            // The Elk was there before, so the Bears are the only legal target.
            ME.target_count(1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 0),
            ME.has(Zone::Graveyard, ELK, 1),
        ]),
    // CR 400.7: the discarded card is a new object, which came from the hand.
    Scenario::new("a creature card that died, went to the hand and was discarded is no target")
        .interaction(&[BOLT, RAISE, STUDY])
        .battlefield(P0, &[BEARS, MOUNTAIN, SWAMP, ISLAND, PLAINS, PLAINS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[BOLT, RAISE, STUDY, CONTINUE])
        .actions(&[
            KILLS_BEARS[0],
            KILLS_BEARS[1],
            KILLS_BEARS[2],
            ME.casts(RAISE),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.casts(STUDY),
            Resolve,
            ME.picks(BEARS),
            ME.picks(FOREST),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.casts(CONTINUE),
            Resolve,
            ME.controls(BEARS, 0),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// "That artifact's mana value" is the permanent's, though the card is in the graveyard. The
/// Sculpting Steel copies a four-mana Icy Manipulator, so each of the two that dies gives four
/// counters, where the Steel card's mana value is three.
const COPY_THAT_DIED: &[Scenario] =
    &[
        Scenario::new(
            "Joven and Chandler get the copied mana value of a Sculpting Steel that dies",
        )
        .interaction(&[STEEL, SHATTER, ICY])
        .battlefield(
            P0,
            &[
                JOVEN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[ICY])
        .hand(P0, &[STEEL, SHATTER, SHATTER])
        .actions(&[
            ME.casts(STEEL),
            Resolve,
            ME.picks_up_to(ICY),
            ME.casts(SHATTER),
            ME.targets(ICY),
            Resolve,
            Resolve,
            ME.counters(JOVEN, CounterKind::PlusOne, 4),
            ME.casts(SHATTER),
            Resolve,
            Resolve,
            ME.counters(JOVEN, CounterKind::PlusOne, 8),
        ]),
    ];

/// "You gain life equal to its toughness": the creature's as it last was on the battlefield.
const TOUGHNESS_THAT_DIED: &[Scenario] =
    &[
        Scenario::new("Grim Feast gains the toughness an anthem gave the creature that died")
            .interaction(&[BOLT, ANTHEM])
            .battlefield(P0, &[GRIM_FEAST, MOUNTAIN])
            .battlefield(P1, &[BEARS, ANTHEM])
            .hand(P0, &[BOLT])
            .actions(&[
                KILLS_BEARS[0],
                KILLS_BEARS[1],
                KILLS_BEARS[2],
                Resolve,
                ME.life(23),
            ]),
        Scenario::new("Grim Feast gains the toughness the creature last had, counters and all")
            .interaction(&[MURDER])
            .battlefield(P0, &[GRIM_FEAST, SWAMP, SWAMP, SWAMP])
            .permanents(P1, GROWN_BEARS)
            .hand(P0, &[MURDER])
            .actions(&[ME.casts(MURDER), Resolve, Resolve, ME.life(24)]),
        Scenario::new("Grim Feast gains the printed toughness of a creature at its printed size")
            .interaction(&[MURDER])
            .battlefield(P0, &[GRIM_FEAST, SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[MURDER])
            .actions(&[ME.casts(MURDER), Resolve, Resolve, ME.life(22)]),
        Scenario::new("Grim Feast gains nothing for an opponent's creature card that is milled")
            .interaction(&[SCOUR])
            .battlefield(P0, &[GRIM_FEAST, ISLAND])
            .library(P0, &[FOREST])
            .library(P1, &[BEARS, BEARS])
            .hand(P0, &[SCOUR])
            .actions(&[
                ME.casts(SCOUR),
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Graveyard, SCOUR, 1),
                ME.life(20),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CALLER, INTO_YOUR_GRAVEYARD),
    (ZUBERA, ZUBERA_THAT_DIED),
    (BARRIN, INTO_YOUR_HAND),
    (CRAWLER, PUT_THERE_FROM_THE_BATTLEFIELD),
    (CONTINUE, DIED_THIS_TURN),
    (JOVEN, COPY_THAT_DIED),
    (GRIM_FEAST, TOUGHNESS_THAT_DIED),
];
