//! Triggers that name what was discarded, attacked or returned, and effects tied to one combat or
//! to a source you control: the cards of one discard ([CR 603.2c]), each player and planeswalker
//! attacked ([CR 508.3e]), a card that returns as a permanent leaves ([CR 610.3]), a creature's
//! controller's next combat phase ([CR 611.2a]) and the first card of a draw step ([CR 504.1]).
//!
//! [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
//! [CR 508.3e]: https://yawgatog.com/resources/magic-rules/#R5083e
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 610.3]: https://yawgatog.com/resources/magic-rules/#R6103
//! [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const TOLUZ: &str = names::TOLUZ_CLEVER_CONDUCTOR;
const RIGO: &str = names::RIGO_STREETWISE_MENTOR;
const LAGRELLA: &str = names::LAGRELLA_THE_MAGPIE;
const SOLOIST: &str = names::SIZZLING_SOLOIST;
const WIRETAPPING: &str = names::WIRETAPPING;
const SPECIALIST: &str = names::EXTRACTION_SPECIALIST;

/// "Draw two cards, then discard two cards."
const STUDY: &str = names::CAREFUL_STUDY;
/// "When this creature enters, look at target opponent's hand. You may exile a nonland card from it
/// until this creature leaves the battlefield."
const BAT: &str = names::DEEP_CAVERN_BAT;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
/// "Scry 1. Draw a card."
const OPT: &str = names::OPT;
const SIEGE: &str = names::INVASION_OF_ZENDIKAR;
/// A 1/1.
const ELF: &str = names::LLANOWAR_ELVES;
/// A 2/1, a 2/2, a 3/3 and a 0/2 with flying that costs {0}.
const ELK: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
/// A creature with flash.
const BLADE: &str = props::FLASH_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;

const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// "Whenever you discard one or more cards, exile them from your graveyard."
const DISCARDED: &[Scenario] = &[
    Scenario::new("the two cards of one discard are exiled, and return as Toluz dies")
        .interaction(&[STUDY, BOLT])
        .battlefield(P0, &[TOLUZ, ISLAND, MOUNTAIN])
        .hand(P0, &[STUDY, BOLT, ELK, BEARS])
        .graveyard(P0, &[WOLF])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(STUDY),
            Resolve,
            ME.picks(ELK),
            ME.picks(BEARS),
            stack(1),
            Resolve,
            ME.has(Zone::Exile, ELK, 1),
            ME.has(Zone::Exile, BEARS, 1),
            // A card that was there before was not discarded, and neither was the spell.
            ME.has(Zone::Graveyard, WOLF, 1),
            ME.has(Zone::Graveyard, STUDY, 1),
            ME.casts(BOLT),
            ME.targets(TOLUZ),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, ELK, 1),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("the cards discarded in the cleanup step are exiled together")
        .battlefield(P0, &[TOLUZ])
        .hand(
            P0,
            &[
                ELK, BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            ME.passes(),
            ME.picks(ELK),
            ME.picks(BEARS),
            stack(1),
            Resolve,
            ME.has(Zone::Exile, ELK, 1),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("a cleanup discard leaves a card exiled from a hand to return there")
        .interaction(&[BAT, BOLT])
        .battlefield(P0, &[TOLUZ, SWAMP, SWAMP, MOUNTAIN])
        .hand(
            P0,
            &[
                BAT, BOLT, PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P1, &[ELK])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(BAT),
            Resolve,
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, ELK, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            ME.passes(),
            ME.picks(PLAINS),
            stack(1),
            Resolve,
            ME.has(Zone::Exile, PLAINS, 1),
            ME.casts(BOLT),
            ME.targets(BAT),
            Resolve,
            THEM.has(Zone::Hand, ELK, 1),
            THEM.controls(ELK, 0),
        ]),
    Scenario::new("an opponent's discard makes Toluz do nothing")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[STUDY])
        .battlefield(P0, &[TOLUZ])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[STUDY, ELK, BEARS])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.casts(STUDY),
            Resolve,
            THEM.picks(ELK),
            THEM.picks(BEARS),
            stack(0),
            THEM.has(Zone::Graveyard, ELK, 1),
        ]),
];

/// "Whenever you attack a player or planeswalker with one or more creatures with power 1 or less".
const DEFENDERS: &[Scenario] = &[
    Scenario::new("attacking a player and their planeswalker draws a card for each")
        .interaction(&[ELF])
        .battlefield(P0, &[RIGO, ELF, THOPTER])
        .battlefield(P1, &[WALKER])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELF),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.attacks_with(THOPTER),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            ME.done_attacking(),
            stack(2),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("only a group with a creature of power 1 or less draws a card, and once")
        .interaction(&[ELF])
        .battlefield(P0, &[RIGO, ELF, THOPTER, BEARS])
        .battlefield(P1, &[WALKER])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            ME.attacks_with(ELF),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.attacks_with(THOPTER),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("attacking a battle draws nothing")
        .interaction(&[SIEGE, ELF])
        .battlefield(P0, &[RIGO, ELF, SIEGE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELF),
            ME.chooses(DecisionKind::AttackTarget, SIEGE),
            ME.done_attacking(),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "When an exiled card enters under your control this way, put two +1/+1 counters on it."
const RETURNED: &[Scenario] = &[
    Scenario::new("your exiled creature returns with two counters, and an opponent's with none")
        .interaction(&[BOLT])
        .battlefield(P0, &[BEARS, PLAINS, FOREST, ISLAND, MOUNTAIN])
        .battlefield(P1, &[WOLF])
        .hand(P0, &[LAGRELLA, BOLT])
        .actions(&[
            ME.casts(LAGRELLA),
            Resolve,
            ME.target_count(2),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, WOLF, 1),
            ME.casts(BOLT),
            ME.targets(LAGRELLA),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(WOLF, 1),
            stack(1),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 2),
            THEM.counters(WOLF, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("a Lagrella that left first exiles nothing and nothing returns")
        .interaction(&[BOLT])
        .battlefield(P0, &[BEARS, PLAINS, FOREST, ISLAND, MOUNTAIN])
        .battlefield(P1, &[WOLF])
        .hand(P0, &[LAGRELLA, BOLT])
        .actions(&[
            ME.casts(LAGRELLA),
            Resolve,
            ME.target_count(2),
            ME.targets(BEARS),
            ME.casts(BOLT),
            ME.targets(LAGRELLA),
            Resolve,
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 0),
            THEM.controls(WOLF, 1),
        ]),
];

/// "That creature attacks during its controller's next combat phase if able."
const NEXT_COMBAT: &[Scenario] = &[
    Scenario::new("the creature must attack in its controller's next combat and in no later one")
        .battlefield(P0, &[SOLOIST])
        .battlefield(P1, &[ELK])
        .hand(P0, &[THOPTER, THOPTER])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Attacking with it is the one choice there is, so nothing is asked.
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(ELK, 1),
            THEM.passes(),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Attacking with it, or not attacking.
            THEM.deciding(DecisionKind::Attacker, 2),
        ]),
    Scenario::new("an ability that resolves during a combat phase waits for the next one")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[
                SOLOIST, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .battlefield(P1, &[ELK, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        // What it could cast keeps player 0 deciding.
        .hand(P0, &[BLADE, BLADE, BLADE])
        .hand(P1, &[ASSAULT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.casts(BLADE),
            Resolve,
            Resolve,
            THEM.passes(),
            ME.casts(BLADE),
            Resolve,
            Resolve,
            THEM.passes(),
            ME.passes(),
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.casts(ASSAULT),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(ELK, 1),
        ]),
];

/// "Whenever you draw your first card during each of your draw steps".
const FIRST_OF_DRAW_STEP: &[Scenario] = &[
    Scenario::new("a card drawn in the upkeep is not the first of the draw step")
        .at(3, P0, TurnStep::Upkeep)
        .interaction(&[OPT])
        .permanents(
            P0,
            &[
                Permanent::new(WIRETAPPING).exiled_with(&[THOPTER]),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[OPT, OPT, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(OPT),
            Resolve,
            ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
            stack(0),
            advance_to(3, TurnStep::Draw),
            stack(1),
            ME.has_cards(Zone::Hand, 8),
            Resolve,
            // The ninth card, so the exiled card may be played.
            ME.has_cards(Zone::Hand, 9),
            ME.chooses(DecisionKind::CastOffer, THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            // The card it drew was the second of the draw step.
            stack(0),
        ]),
    Scenario::new("with eight cards in hand the exiled card stays in exile")
        .at(3, P0, TurnStep::Upkeep)
        .permanents(P0, &[Permanent::new(WIRETAPPING).exiled_with(&[THOPTER])])
        .hand(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .actions(&[
            advance_to(3, TurnStep::Draw),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 8),
            stack(0),
            ME.controls(THOPTER, 0),
        ]),
];

/// "That creature can't attack or block for as long as you control this creature."
const WHILE_YOU_CONTROL_THIS: &[Scenario] = &[
    Scenario::new("the returned creature can attack once Extraction Specialist has left")
        .interaction(&[BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .hand(P0, &[SPECIALIST, BOLT])
        .graveyard(P0, &[BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SPECIALIST),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.casts(BOLT),
            ME.targets(SPECIALIST),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("the returned creature can't attack while you control Extraction Specialist")
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .hand(P0, &[SPECIALIST])
        .graveyard(P0, &[BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SPECIALIST),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            // Attacking with the Specialist, or not attacking.
            ME.deciding(DecisionKind::Attacker, 2),
        ]),
];

/// These scenarios, listed under the card each is about.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TOLUZ, DISCARDED),
    (RIGO, DEFENDERS),
    (LAGRELLA, RETURNED),
    (SOLOIST, NEXT_COMBAT),
    (WIRETAPPING, FIRST_OF_DRAW_STEP),
    (SPECIALIST, WHILE_YOU_CONTROL_THIS),
];
