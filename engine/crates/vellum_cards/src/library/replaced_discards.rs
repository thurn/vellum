//! Replacements of where a discarded card goes
//! ([CR 614](https://yawgatog.com/resources/magic-rules/#R614)).

use vellum_card::Purpose;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Pick, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const LIEGE: &str = names::WILT_LEAF_LIEGE;
const ACADEMY: &str = names::NEPHALIA_ACADEMY;
const LENG: &str = names::LIBRARY_OF_LENG;
const TEMPER: &str = names::FIERY_TEMPER;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;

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
    Scenario::new("a discard you may make, if you do, is a cost and not offered the library")
        .interaction(&[names::KICKOFF_CELEBRATIONS])
        .hand(P0, &[names::KICKOFF_CELEBRATIONS, BEARS])
        .battlefield(P0, &[LENG, names::MOUNTAIN, names::MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::KICKOFF_CELEBRATIONS),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("a bare discard you may make is the effect's and offered the library")
        .interaction(&[names::HAG_HEDGE_MAGE])
        .hand(P0, &[names::HAG_HEDGE_MAGE, BEARS])
        .battlefield(P0, &[LENG, SWAMP, SWAMP, SWAMP])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::HAG_HEDGE_MAGE),
            Resolve,
            ME.targets_player(ME),
            Resolve,
            ME.yes(),
            ME.yes(),
            ME.library_top(&[BEARS, ISLAND]),
        ]),
    Scenario::new("a discard made if a condition holds, then paid for, is not offered the library")
        .interaction(&[names::CHANDRAS_DEFEAT, names::CHANDRA_NOVICE_PYROMANCER])
        .hand(P0, &[names::CHANDRAS_DEFEAT, BEARS])
        .battlefield(
            P0,
            &[LENG, names::MOUNTAIN, names::CHANDRA_NOVICE_PYROMANCER],
        )
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::CHANDRAS_DEFEAT),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("learn's discard is a cost and not offered the library")
        .interaction(&[names::POP_QUIZ])
        .hand(P0, &[names::POP_QUIZ, BEARS])
        .battlefield(P0, &[LENG, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::POP_QUIZ),
            Resolve,
            ME.answers(
                DecisionKind::Mode,
                Pick::Number {
                    n: Purpose::LEARN_REDRAW as u64,
                },
            ),
            ME.picks(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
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

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LIEGE, DISCARDED_BY_OPPONENT),
    (ACADEMY, DISCARDED_TO_LIBRARY_TOP),
    (LENG, EFFECT_DISCARD_TO_TOP),
];
