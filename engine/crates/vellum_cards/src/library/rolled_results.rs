//! What the result of a roll decides: the row of a results table read with what was added to the
//! roll ([CR 706.2], [CR 706.3a]), a reflexive trigger's targets ([CR 603.12]), and the counters of
//! a trigger that reads the result. Gale's Redirection, Wyll's Reversal, Iron Mastiff, Wand of
//! Wonder, Ancient Brass Dragon, Ancient Bronze Dragon, Vexing Puzzlebox and Wyll, Blade of
//! Frontiers.
//!
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
//! [CR 706.3a]: https://yawgatog.com/resources/magic-rules/#R7063a

use vellum_card::{CounterKind, Zone};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;

const GALE: &str = names::GALES_REDIRECTION;
const REVERSAL: &str = names::WYLLS_REVERSAL;
const MASTIFF: &str = names::IRON_MASTIFF;
const WAND: &str = names::WAND_OF_WONDER;
const BRASS: &str = names::ANCIENT_BRASS_DRAGON;
const BRONZE: &str = names::ANCIENT_BRONZE_DRAGON;
const PUZZLEBOX: &str = names::VEXING_PUZZLEBOX;
const WYLL: &str = names::WYLL_BLADE_OF_FRONTIERS;

/// A 2/2 for {1}{G}, a 1/1 for {G} and a 3/3 for {2}{G}.
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const COURSER: &str = names::CENTAUR_COURSER;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;

/// Player 1 casts Grizzly Bears, mana value 2, into Gale's Redirection.
const REDIRECTED: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[ISLAND; 7])
    .library(P0, &[ISLAND; 3])
    .library(P1, &[FOREST; 3])
    .hand(P0, &[GALE])
    .battlefield(P1, &[FOREST, FOREST])
    .hand(P1, &[BEARS]);

const REDIRECT: [Action; 4] = [
    THEM.casts(BEARS),
    ME.casts(GALE),
    // Nobody can respond, so it resolves at once.
    THEM.has(Zone::Exile, BEARS, 1),
    advance_to(3, TurnStep::PrecombatMain),
];

const REDIRECTIONS: &[Scenario] = &[
    REDIRECTED
        .titled(
            "Gale's Redirection adds the mana value, and at 14 the card is paid for in any color",
        )
        .rolls(&[12])
        .actions(&[
            REDIRECT[0],
            REDIRECT[1],
            REDIRECT[2],
            REDIRECT[3],
            ME.casts(BEARS),
            ME.tapped(ISLAND, 2),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    REDIRECTED
        .titled("Gale's Redirection lets the card be cast for nothing at 15")
        .rolls(&[13])
        .actions(&[
            REDIRECT[0],
            REDIRECT[1],
            REDIRECT[2],
            REDIRECT[3],
            ME.casts(BEARS),
            ME.tapped(ISLAND, 0),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    REDIRECTED
        .titled("a natural 20 with the mana value added is in Gale's Redirection's open row")
        .rolls(&[20])
        .actions(&[
            REDIRECT[0],
            REDIRECT[1],
            REDIRECT[2],
            REDIRECT[3],
            ME.casts(BEARS),
            ME.tapped(ISLAND, 0),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// Player 1 aims Lightning Bolt at player 0, whose greatest power is Centaur Courser's 3.
const REVERSED: Scenario = Scenario::setup()
    .interaction(&[BOLT, COURSER, ELVES])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[COURSER, ELVES, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[REVERSAL])
    .battlefield(P1, &[MOUNTAIN])
    .hand(P1, &[BOLT]);

const REVERSALS: &[Scenario] = &[
    REVERSED
        .titled("Wyll's Reversal adds the greatest power once and only changes the target at 14")
        .rolls(&[11])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(REVERSAL),
            Resolve,
            ME.targets_player(THEM),
            // Whatever is on the stack resolves, and a copy would deal 3 damage more.
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.life(17),
        ]),
    REVERSED
        .titled("Wyll's Reversal changes the target and copies the spell at 15")
        .rolls(&[12])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(REVERSAL),
            Resolve,
            ME.targets_player(THEM),
            // The copy keeps its target.
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            Resolve,
            ME.life(20),
            THEM.life(14),
        ]),
    // Divination has no target, so the Lightning Bolt is the only spell to choose.
    REVERSED
        .titled("Wyll's Reversal can't target a spell without targets")
        .interaction(&[BOLT, COURSER, ELVES, DIVINATION])
        .rolls(&[1])
        .battlefield(P1, &[MOUNTAIN, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[BOLT, DIVINATION])
        .actions(&[
            THEM.casts(DIVINATION),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(REVERSAL),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
];

const FOUGHT: Action = advance_to(1, TurnStep::PostcombatMain);

const THREE: Scenario = Scenario::setup()
    .seats(3)
    .library(P0, &[MOUNTAIN; 4])
    .library(P1, &[MOUNTAIN; 4])
    .library(P2, &[MOUNTAIN; 4]);

/// Iron Mastiff attacks player 1 and Grizzly Bears player 2.
const TWO_ATTACKED: Scenario = THREE.battlefield(P0, &[MASTIFF, BEARS]);

const SPLIT: [Action; 6] = [
    ME.attacks_with(MASTIFF),
    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
    ME.attacks_with(BEARS),
    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
    Resolve,
    FOUGHT,
];

const MASTIFFS: &[Scenario] = &[
    TWO_ATTACKED
        .titled("Iron Mastiff rolls for each player attacked and keeps only the highest roll")
        .rolls(&[4, 12])
        .actions(&[
            SPLIT[0],
            SPLIT[1],
            SPLIT[2],
            SPLIT[3],
            SPLIT[4],
            SPLIT[5],
            // Its ability and then its attack.
            Player(P1).life(12),
            Player(P2).life(18),
            ME.life(20),
        ]),
    TWO_ATTACKED
        .titled("Iron Mastiff's 20 deals damage to each opponent")
        .rolls(&[20, 3])
        .actions(&[
            SPLIT[0],
            SPLIT[1],
            SPLIT[2],
            SPLIT[3],
            SPLIT[4],
            SPLIT[5],
            Player(P1).life(12),
            Player(P2).life(14),
            ME.life(20),
        ]),
    TWO_ATTACKED
        .titled("two low rolls have Iron Mastiff deal damage to its controller once")
        .rolls(&[9, 9])
        .actions(&[
            SPLIT[0],
            SPLIT[1],
            SPLIT[2],
            SPLIT[3],
            SPLIT[4],
            SPLIT[5],
            Player(P1).life(16),
            Player(P2).life(18),
            ME.life(16),
        ]),
];

/// Each opponent's first instant or sorcery card is under one other card.
const WONDERS: Scenario = Scenario::setup()
    .seats(3)
    .interaction(&[BOLT, DIVINATION])
    .library(P0, &[MOUNTAIN; 4])
    .library(P1, &[PLAINS, BOLT, FOREST])
    .library(P2, &[PLAINS, DIVINATION, FOREST])
    .battlefield(P0, &[WAND, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN]);

const WANDS: &[Scenario] = &[
    WONDERS
        .titled("Wand of Wonder casts one spell of those exiled from both opponents at 9")
        .rolls(&[9])
        .actions(&[
            ME.activates(WAND, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            Player(P1).has(Zone::Exile, BOLT, 1),
            Player(P1).has_cards(Zone::Library, 2),
            Player(P1).has(Zone::Library, PLAINS, 1),
            Player(P2).has_cards(Zone::Library, 2),
            Player(P2).has(Zone::Graveyard, DIVINATION, 1),
        ]),
    WONDERS
        .titled("Wand of Wonder casts a spell from each opponent at 10")
        .rolls(&[10])
        .actions(&[
            ME.activates(WAND, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(Player(P2)),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            Player(P2).life(17),
            Player(P1).has(Zone::Graveyard, BOLT, 1),
        ]),
    WONDERS
        .titled("an opponent with no instant or sorcery card shuffles every card back")
        .interaction(&[DIVINATION])
        .rolls(&[20])
        .library(P1, &[PLAINS, FOREST])
        .actions(&[
            ME.activates(WAND, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            Resolve,
            Player(P1).has_cards(Zone::Library, 2),
            Player(P1).has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Hand, 2),
        ]),
];

const BRASS_ATTACK: Scenario = Scenario::setup()
    .interaction(&[COURSER, ELVES])
    .battlefield(P0, &[BRASS])
    .graveyard(P0, &[BEARS])
    .graveyard(P1, &[COURSER, ELVES]);

/// The dragon deals its damage, the die is rolled, and then targets are chosen.
const HIT: [Action; 3] = [
    ME.attacks_with(BRASS),
    advance_to(1, TurnStep::CombatDamage),
    Resolve,
];

const BRASSES: &[Scenario] = &[
    BRASS_ATTACK
        .titled("Ancient Brass Dragon's result is shared by targets in two graveyards")
        .rolls(&[5])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            ME.target_count(2),
            ME.targets(BEARS),
            ME.targets(COURSER),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(COURSER, 1),
            THEM.has(Zone::Graveyard, ELVES, 1),
        ]),
    BRASS_ATTACK
        .titled("Ancient Brass Dragon may choose no target")
        .rolls(&[20])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            ME.target_count(0),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Graveyard, COURSER, 1),
        ]),
];

const BRONZES: &[Scenario] = &[Scenario::setup()
    .titled("Ancient Bronze Dragon puts the result in counters on each of two creatures")
    .interaction(&[ELVES])
    .rolls(&[7])
    .battlefield(P0, &[BRONZE, ELVES])
    .battlefield(P1, &[])
    .actions(&[
        ME.attacks_with(BRONZE),
        ME.done_attacking(),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        ME.target_count(2),
        ME.targets(BRONZE),
        Resolve,
        ME.counters(BRONZE, CounterKind::PlusOne, 7),
        ME.counters(ELVES, CounterKind::PlusOne, 7),
    ])];

const CHARGE: CounterKind = CounterKind::Charge;

/// Only Vexing Puzzlebox can pay for the Lightning Bolt.
const PUZZLED: Scenario = Scenario::setup()
    .interaction(&[BOLT])
    .battlefield(P0, &[PUZZLEBOX])
    .hand(P0, &[BOLT]);

const PUZZLES: &[Scenario] = &[
    PUZZLED
        .titled("Vexing Puzzlebox rolls as it makes mana, and its counters wait for the stack")
        .rolls(&[13])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            // The Lightning Bolt and the trigger above it.
            stack(2),
            ME.counters(PUZZLEBOX, CHARGE, 0),
            Resolve,
            ME.counters(PUZZLEBOX, CHARGE, 13),
            THEM.life(20),
            Resolve,
            THEM.life(17),
        ]),
    PUZZLED
        .titled("Vexing Puzzlebox counts only the die Wyll keeps, and Wyll grows once")
        .interaction(&[BOLT, WYLL])
        .rolls(&[6, 17])
        .battlefield(P0, &[PUZZLEBOX, WYLL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, WYLL),
            stack(3),
            Resolve,
            Resolve,
            ME.counters(PUZZLEBOX, CHARGE, 17),
            ME.pt(WYLL, 2, 2),
        ]),
    Scenario::setup()
        .titled("Vexing Puzzlebox trades 100 counters for an artifact from the library")
        .interaction(&[MASTIFF])
        .permanents(P0, &[Permanent::new(PUZZLEBOX).counters(CHARGE, 100)])
        .library(P0, &[ISLAND, MASTIFF, ISLAND])
        .actions(&[
            ME.activates(PUZZLEBOX, 2),
            ME.counters(PUZZLEBOX, CHARGE, 0),
            Resolve,
            ME.picks_up_to(MASTIFF),
            ME.controls(MASTIFF, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GALE, REDIRECTIONS),
    (REVERSAL, REVERSALS),
    (MASTIFF, MASTIFFS),
    (WAND, WANDS),
    (BRASS, BRASSES),
    (BRONZE, BRONZES),
    (PUZZLEBOX, PUZZLES),
];
