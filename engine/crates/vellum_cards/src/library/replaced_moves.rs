//! Replacements of how a permanent enters that count other creatures, of the discards an opponent
//! causes, and of the combat damage one creature deals and is dealt
//! ([CR 614](https://yawgatog.com/resources/magic-rules/#R614)).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BANNER: &str = names::BANNER_OF_KINSHIP;
const FOG_BANK: &str = names::FOG_BANK;
const ZEGANA: &str = names::PRIME_SPEAKER_ZEGANA;
const LIEGE: &str = names::WILT_LEAF_LIEGE;
const ACADEMY: &str = names::NEPHALIA_ACADEMY;
const LENG: &str = names::LIBRARY_OF_LENG;
const TEMPER: &str = names::FIERY_TEMPER;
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

/// "If an effect causes you to discard a card, discard it, but you may put it on top of your
/// library instead of into your graveyard."
pub const EFFECT_DISCARD_TO_TOP: &[Scenario] = &[
    Scenario::new("a card your own spell has you discard may go on top of your library")
        .interaction(&[names::THIRST_FOR_IDENTITY])
        .hand(P0, &[names::THIRST_FOR_IDENTITY])
        .battlefield(P0, &[LENG, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::THIRST_FOR_IDENTITY),
            Resolve,
            ME.yes(),
            ME.no(),
            ME.has_cards(Zone::Hand, 1),
            ME.has(Zone::Graveyard, ISLAND, 1),
        ]),
    Scenario::new("a discard that pays a cost while a spell resolves is not offered the library")
        .interaction(&[names::THIRST_FOR_IDENTITY])
        .hand(P0, &[names::THIRST_FOR_IDENTITY, BEARS])
        .battlefield(P0, &[LENG, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::THIRST_FOR_IDENTITY),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 3),
        ]),
];

/// "If a spell or ability an opponent controls causes you to discard a card, you may reveal that
/// card and put it on top of your library instead of putting it anywhere else."
pub const DISCARDED_TO_LIBRARY_TOP: &[Scenario] = &[
    Scenario::new("a card an opponent's spell has you discard goes on top of your library")
        .interaction(&[names::THOUGHTSEIZE])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.yes(),
            ME.library_top(&[BEARS, ISLAND]),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("the player who discards may decline")
        .interaction(&[names::THOUGHTSEIZE])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.no(),
            ME.library_top(&[ISLAND]),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("an opponent's triggered ability causes the discard")
        .interaction(&[names::RAVENOUS_RATS])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[names::RAVENOUS_RATS])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::RAVENOUS_RATS),
            Resolve,
            Resolve,
            ME.yes(),
            ME.library_top(&[BEARS, ISLAND]),
        ]),
    Scenario::new("a random discard an opponent causes may go on top too")
        .interaction(&[names::HYMN_TO_TOURACH])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[names::HYMN_TO_TOURACH])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::HYMN_TO_TOURACH),
            THEM.targets_player(ME),
            Resolve,
            ME.yes(),
            ME.library_top(&[BEARS, ISLAND]),
        ]),
    Scenario::new("each of several cards is asked about, after all of them are chosen")
        .interaction(&[names::MIND_ROT])
        .hand(P0, &[BEARS, WOLF, SWAMP])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P1, &[names::MIND_ROT])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::MIND_ROT),
            THEM.targets_player(ME),
            Resolve,
            ME.picks(BEARS),
            ME.has_cards(Zone::Hand, 3),
            ME.picks(WOLF),
            ME.has_cards(Zone::Hand, 3),
            ME.no(),
            ME.yes(),
            ME.has_cards(Zone::Graveyard, 1),
            ME.has_cards(Zone::Library, 3),
            ME.has(Zone::Hand, SWAMP, 1),
        ]),
    Scenario::new("three cards put on top are arranged by their owner")
        .interaction(&[names::THREE_TRAGEDIES])
        .hand(P0, &[BEARS, WOLF, SWAMP])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP; 5])
        .hand(P1, &[names::THREE_TRAGEDIES])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THREE_TRAGEDIES),
            THEM.targets_player(ME),
            Resolve,
            ME.picks(BEARS),
            ME.picks(WOLF),
            ME.yes(),
            ME.yes(),
            ME.yes(),
            // The lowest is picked first.
            ME.picks(WOLF),
            ME.picks(SWAMP),
            ME.library_top(&[BEARS, SWAMP, WOLF, ISLAND]),
        ]),
    Scenario::new("the other order of the same three cards")
        .interaction(&[names::THREE_TRAGEDIES])
        .hand(P0, &[BEARS, WOLF, SWAMP])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP; 5])
        .hand(P1, &[names::THREE_TRAGEDIES])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THREE_TRAGEDIES),
            THEM.targets_player(ME),
            Resolve,
            ME.picks(BEARS),
            ME.picks(WOLF),
            ME.yes(),
            ME.yes(),
            ME.yes(),
            ME.picks(SWAMP),
            ME.picks(BEARS),
            ME.library_top(&[WOLF, BEARS, SWAMP, ISLAND]),
        ]),
    Scenario::new("two Academies ask once about one card")
        .interaction(&[names::THOUGHTSEIZE])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY, ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("a card put on top was still discarded, so an opponent's Megrim triggers")
        .interaction(&[names::THOUGHTSEIZE, names::MEGRIM])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, names::MEGRIM])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.yes(),
            ME.library_top(&[BEARS]),
            stack(1),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("a card with madness put on top is not exiled and can't be cast")
        .interaction(&[names::THOUGHTSEIZE, TEMPER])
        .hand(P0, &[TEMPER])
        .battlefield(P0, &[ACADEMY, names::MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.yes(),
            ME.library_top(&[TEMPER, ISLAND]),
            ME.has_cards(Zone::Exile, 0),
            stack(0),
        ]),
    Scenario::new("a card with madness not put on top is exiled by it")
        .interaction(&[names::THOUGHTSEIZE, TEMPER])
        .hand(P0, &[TEMPER])
        .battlefield(P0, &[ACADEMY, names::MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.no(),
            ME.has(Zone::Exile, TEMPER, 1),
            stack(1),
        ]),
    Scenario::new("a card put on top is not exiled by an effect that replaces the graveyard")
        .interaction(&[names::THOUGHTSEIZE, names::REST_IN_PEACE])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, names::REST_IN_PEACE])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.yes(),
            ME.library_top(&[BEARS, ISLAND]),
            ME.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("a declined card is still exiled by the effect that replaces the graveyard")
        .interaction(&[names::THOUGHTSEIZE, names::REST_IN_PEACE])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, names::REST_IN_PEACE])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.no(),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("a card that replaces its own discard goes on top or onto the battlefield")
        .interaction(&[names::MIND_ROT, LIEGE])
        .hand(P0, &[LIEGE, LIEGE])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P1, &[names::MIND_ROT])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::MIND_ROT),
            THEM.targets_player(ME),
            Resolve,
            ME.yes(),
            ME.no(),
            ME.library_top(&[LIEGE, ISLAND]),
            ME.controls(LIEGE, 1),
        ]),
    Scenario::new("a discard you choose to pay to an opponent's ability may go on top")
        .interaction(&[names::SUNSET_SABOTEUR, names::LIGHTNING_BOLT])
        .hand(P0, &[BEARS, names::LIGHTNING_BOLT])
        .battlefield(P0, &[ACADEMY, names::MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[names::SUNSET_SABOTEUR])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(names::SUNSET_SABOTEUR),
            Resolve,
            ME.yes(),
            ME.yes(),
            ME.library_top(&[BEARS, ISLAND]),
            Resolve,
            THEM.controls(names::SUNSET_SABOTEUR, 0),
        ]),
    Scenario::new("a discard that pays for your own spell goes to your graveyard")
        .interaction(&[names::THRILL_OF_POSSIBILITY])
        .hand(P0, &[BEARS, names::THRILL_OF_POSSIBILITY])
        .battlefield(P0, &[ACADEMY, names::MOUNTAIN, names::MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::THRILL_OF_POSSIBILITY),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("your own spell that has you discard puts the card into your graveyard")
        .interaction(&[names::MIND_ROT])
        .hand(P0, &[BEARS, names::MIND_ROT])
        .battlefield(P0, &[ACADEMY, SWAMP, SWAMP, SWAMP])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::MIND_ROT),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.library_top(&[ISLAND]),
        ]),
    Scenario::new("a card discarded in your cleanup step goes to your graveyard")
        .hand(P0, &[SWAMP; 8])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            ME.has(Zone::Graveyard, SWAMP, 1),
            ME.library_top(&[ISLAND]),
        ]),
    Scenario::new("an Academy an opponent controls does nothing for your discard")
        .interaction(&[names::THOUGHTSEIZE])
        .hand(P0, &[BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, ACADEMY])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("an Academy an opponent has gained control of no longer works for its owner")
        .interaction(&[names::ZEALOUS_CONSCRIPTS, names::THOUGHTSEIZE])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(
            P1,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                SWAMP,
            ],
        )
        .hand(P1, &[names::ZEALOUS_CONSCRIPTS, names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::ZEALOUS_CONSCRIPTS),
            Resolve,
            THEM.targets(ACADEMY),
            Resolve,
            THEM.controls(ACADEMY, 1),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    // The players are asked in turn order (CR 101.4), not in the order of the cards' names.
    Scenario::new("players who discard together are asked in turn order")
        .seats(3)
        .interaction(&[names::BURGLAR_RAT])
        // The land left to play stops the game before the next player draws.
        .hand(P0, &[names::BURGLAR_RAT, ISLAND])
        .battlefield(P0, &[SWAMP, SWAMP])
        .battlefield(P1, &[ACADEMY])
        .hand(P1, &[SWAMP])
        .library(P1, &[ISLAND, ISLAND])
        .battlefield(P2, &[ACADEMY])
        .hand(P2, &[BEARS])
        .library(P2, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::BURGLAR_RAT),
            Resolve,
            Resolve,
            THEM.yes(),
            Player(P2).no(),
            THEM.library_top(&[SWAMP, ISLAND]),
            Player(P2).has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("in a shared-deck game the card goes on the shared library as a discard")
        .shared()
        .interaction(&[names::THOUGHTSEIZE, names::MEGRIM])
        .hand(P0, &[BEARS])
        .battlefield(P0, &[ACADEMY])
        .shared_library(&[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, names::MEGRIM])
        .hand(P1, &[names::THOUGHTSEIZE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::THOUGHTSEIZE),
            THEM.targets_player(ME),
            Resolve,
            ME.yes(),
            ME.library_top(&[BEARS, ISLAND]),
            stack(1),
            Resolve,
            ME.life(18),
        ]),
];

const ANAFENZA: &str = names::ANAFENZA_THE_FOREMOST;

/// "If a nontoken creature an opponent owns would die or a creature card not on the battlefield
/// would be put into an opponent's graveyard, exile that card instead." (CR 614.1a, CR 700.4.)
pub const GRAVEYARD_BY_ZONE: &[Scenario] = &[
    Scenario::new("Anafenza exiles a stolen attacker owned by an opponent when it dies")
        .interaction(&[names::ACT_OF_TREASON, names::MURDER])
        .battlefield(P0, &[ANAFENZA, names::MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::ACT_OF_TREASON, names::MURDER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(names::ACT_OF_TREASON),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            ME.passes(),
            ME.attacks_with(ANAFENZA),
            ME.attacks_with(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.casts(names::MURDER),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ]),
    Scenario::new("Anafenza exiles nontoken creatures of both opponents in a three-player game")
        .seats(3)
        .interaction(&[names::MURDER])
        .battlefield(P0, &[ANAFENZA, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::MURDER, names::MURDER])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[WOLF])
        .actions(&[
            ME.casts(names::MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.casts(names::MURDER),
            ME.targets(WOLF),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
            Player(P2).has(Zone::Exile, WOLF, 1),
            Player(P2).has(Zone::Graveyard, WOLF, 0),
        ]),
    Scenario::new("Anafenza lets an opponent's creature token die to the graveyard")
        .interaction(&[names::RAISE_THE_ALARM, names::MURDER])
        .battlefield(P0, &[ANAFENZA, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::MURDER])
        .battlefield(P1, &[names::PLAINS, names::PLAINS])
        .hand(P1, &[names::RAISE_THE_ALARM])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(names::RAISE_THE_ALARM),
            Resolve,
            THEM.passes(),
            ME.casts(names::MURDER),
            ME.targets("Soldier Token"),
            THEM.controls("Soldier Token", 1),
            THEM.has(Zone::Exile, "Soldier Token", 0),
        ]),
    Scenario::new("Anafenza exiles an opponent's discarded creature card")
        .interaction(&[names::THOUGHTSEIZE])
        .battlefield(P0, &[ANAFENZA, SWAMP])
        .hand(P0, &[names::THOUGHTSEIZE])
        .hand(P1, &[BEARS])
        .actions(&[
            ME.casts(names::THOUGHTSEIZE),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ]),
    Scenario::new("Anafenza lets a milled land go to an opponent's graveyard")
        .interaction(&[names::TOME_SCOUR])
        .battlefield(P0, &[ANAFENZA, ISLAND])
        .hand(P0, &[names::TOME_SCOUR])
        .library(P1, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(names::TOME_SCOUR),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, FOREST, 5),
            THEM.has(Zone::Exile, FOREST, 0),
        ]),
    Scenario::new("Anafenza exiles an animated land that dies as a creature")
        .interaction(&[names::MUTAVAULT, names::MURDER])
        .battlefield(P0, &[ANAFENZA, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::MURDER])
        .battlefield(P1, &[names::MUTAVAULT, ISLAND])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.activates(names::MUTAVAULT, 1),
            Resolve,
            THEM.passes(),
            ME.casts(names::MURDER),
            ME.targets(names::MUTAVAULT),
            Resolve,
            THEM.has(Zone::Exile, names::MUTAVAULT, 1),
            THEM.has(Zone::Graveyard, names::MUTAVAULT, 0),
        ]),
    Scenario::new("Anafenza lets a creature card that is not a creature on the battlefield go to the graveyard")
        .interaction(&[names::ONE_WITH_THE_STARS, names::NATURALIZE])
        .battlefield(P0, &[ANAFENZA, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST])
        .hand(P0, &[names::ONE_WITH_THE_STARS, names::NATURALIZE])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(names::ONE_WITH_THE_STARS),
            ME.targets(BEARS),
            Resolve,
            ME.casts(names::NATURALIZE),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BANNER, CHOSEN_TYPE_COUNTERS),
    (FOG_BANK, NO_COMBAT_DAMAGE),
    (ZEGANA, GREATEST_POWER_COUNTERS),
    (LIEGE, DISCARDED_BY_OPPONENT),
    (ACADEMY, DISCARDED_TO_LIBRARY_TOP),
    (LENG, EFFECT_DISCARD_TO_TOP),
    (ANAFENZA, GRAVEYARD_BY_ZONE),
];
