//! Restrictions and changes that last only while their source permits them: an Aura that keeps the
//! creature it enchants from attacking the Aura's controller ([CR 508.1c]), read for whoever
//! controls the Aura now ([CR 109.5]), a token by its name, the creatures of each player who
//! accepted an offer, a land's added type while it has a counter ([CR 611.2b]), and spells with
//! flash in one step. Also a beginning phase added after each postcombat main phase ([CR 500.8]).
//!
//! [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
//! [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b

use vellum_engine::card::Subtype;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const DUTY: &str = names::VOW_OF_DUTY;
const LIGHTNING: &str = names::VOW_OF_LIGHTNING;
const RITE: &str = names::RITE_OF_THE_RAGING_STORM;
const RAGER: &str = "Lightning Rager";
const ADVOKIST: &str = names::ORZHOV_ADVOKIST;
const SPHINX: &str = names::SPHINX_OF_THE_SECOND_SUN;
const XOLATOYAC: &str = names::XOLATOYAC_THE_SMILING_FLOOD;
const PHANTOM: &str = names::FINAL_WORD_PHANTOM;
const STEAL: &str = names::STEAL_ENCHANTMENT;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const WALKER: &str = props::PLANESWALKER.card;
const SORCERY: &str = props::SORCERY.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const P3: Player = Player(P2);

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// The enchanted creature can attack neither the Aura's controller nor their planeswalker, and
/// nothing else is kept from it.
const ENCHANTED_CREATURE: &[Scenario] = &[
    Scenario::new("a creature with a Vow attacks neither its controller nor their planeswalker")
        .hand(P0, &[DUTY])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, WALKER])
        .battlefield(P1, &[GROUND, FLIER])
        .actions(&[
            ME.casts(DUTY),
            ME.targets(GROUND),
            Resolve,
            THEM.pt(GROUND, 4, 3),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Done and the flier.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(FLIER),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(FLIER, 1),
            THEM.attacking(GROUND, 0),
        ]),
    Scenario::new(
        "a creature attacks a Vow's former controller once its own controller has the Vow",
    )
    .interaction(&[STEAL])
    .hand(P0, &[DUTY])
    .battlefield(P0, &[PLAINS; 3])
    .hand(P1, &[STEAL])
    .battlefield(P1, &[GROUND, ISLAND, ISLAND])
    .library(P1, &[ISLAND; 3])
    .actions(&[
        ME.casts(DUTY),
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(STEAL),
        Resolve,
        THEM.controls(DUTY, 1),
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(GROUND),
        advance_to(2, TurnStep::PostcombatMain),
        ME.life(16),
        // Vigilance.
        THEM.tapped(GROUND, 0),
    ]),
];

/// With another player to attack, the enchanted creature may attack that one.
const ANOTHER_PLAYER: &[Scenario] =
    &[
        Scenario::new("a creature with an opponent's Vow attacks the third player")
            .seats(3)
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[LIGHTNING])
            .battlefield(P0, &[MOUNTAIN; 3])
            .battlefield(P1, &[GROUND])
            .library(P1, &[PLAINS; 3])
            .actions(&[
                ME.casts(LIGHTNING),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(GROUND),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                P3.life(16),
            ]),
    ];

/// Each player gets a token in their own upkeep, which can't attack the enchantment's controller.
const NAMED_TOKEN: &[Scenario] = &[
    Scenario::new("an opponent's Lightning Rager can't attack the Rite's controller")
        .battlefield(P0, &[RITE])
        .battlefield(P1, &[GROUND])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            THEM.controls(RAGER, 1),
            ME.controls(RAGER, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Done and the other creature.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.done_attacking(),
            advance_to(2, TurnStep::End),
            Resolve,
            THEM.controls(RAGER, 0),
        ]),
    Scenario::new("an opponent's Lightning Rager attacks the third player")
        .seats(3)
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[RITE])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(RAGER),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            P3.life(15),
        ]),
];

/// Player 0's upkeep of turn 4 comes next, with a creature for each opponent.
const OFFER: Scenario = Scenario::setup()
    .seats(3)
    .at(3, P2, TurnStep::PostcombatMain)
    .battlefield(P0, &[ADVOKIST])
    .battlefield(P1, &[GROUND])
    .battlefield(P2, &[FLIER])
    .library(P0, &[PLAINS; 3])
    .library(P1, &[PLAINS; 3])
    .library(P2, &[PLAINS; 3]);

/// Only the creatures of a player who put the counters are kept from attacking you, and only until
/// your next turn.
const ACCEPTING_PLAYERS: &[Scenario] = &[
    OFFER
        .titled("only the player who takes Orzhov Advokist's counters can't attack its controller")
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            THEM.yes(),
            P3.no(),
            ME.counters(ADVOKIST, CounterKind::PlusOne, 0),
            THEM.counters(GROUND, CounterKind::PlusOne, 2),
            P3.counters(FLIER, CounterKind::PlusOne, 0),
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Player 2 is the one player it can attack.
            THEM.attacks_with(GROUND),
            P3.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(5, TurnStep::PostcombatMain),
            ME.life(20),
            P3.life(16),
            advance_to(6, TurnStep::BeginningOfCombat),
            P3.passes(),
            P3.attacks_with(FLIER),
            attacks(P3, ME),
            advance_to(6, TurnStep::PostcombatMain),
            ME.life(17),
        ]),
    Scenario::new("a player who refuses Orzhov Advokist's next offer attacks its controller again")
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[ADVOKIST])
        .battlefield(P1, &[GROUND])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            THEM.yes(),
            ME.pt(ADVOKIST, 3, 6),
            THEM.pt(GROUND, 4, 3),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            THEM.no(),
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(6, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            advance_to(6, TurnStep::DeclareAttackers),
            THEM.attacking(GROUND, 1),
        ]),
];

/// The ban is on whatever the player controls as they attack, so it covers a token made after it
/// began ([CR 611.2c]). A player with no creature is offered nothing.
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
const LATER_CREATURE: &[Scenario] = &[OFFER
    .titled("a creature that arrives after Orzhov Advokist's offer can't attack its controller")
    .interaction(&[RITE])
    .battlefield(P1, &[RITE, GROUND])
    .battlefield(P2, &[])
    .actions(&[
        advance_to(4, TurnStep::Upkeep),
        // The Rite makes player 0's token first.
        Resolve,
        Resolve,
        ME.no(),
        THEM.yes(),
        advance_to(4, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(5, TurnStep::Upkeep),
        Resolve,
        advance_to(5, TurnStep::BeginningOfCombat),
        THEM.passes(),
        // Player 2 is the one player it can attack.
        THEM.attacks_with(RAGER),
        THEM.done_attacking(),
        advance_to(5, TurnStep::PostcombatMain),
        ME.life(20),
        P3.life(15),
    ])];

/// Player 0 controls the Sphinx and takes the next turn.
const SUNSET: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::PostcombatMain)
    .battlefield(P0, &[SPHINX])
    .library(P0, &[PLAINS; 5]);

/// The added untap, upkeep and draw steps come after each postcombat main phase, before the end
/// step. Each scenario starts in the turn before, because the `XMage` harness skips the untap and draw
/// of its opening turn.
const ADDED_BEGINNINGS: &[Scenario] = &[
    SUNSET
        .titled("Sphinx of the Second Sun untaps and draws again before the end step")
        .actions(&[
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPHINX),
            advance_to(3, TurnStep::PostcombatMain),
            Resolve,
            ME.tapped(SPHINX, 1),
            ME.has_cards(Zone::Hand, 1),
            advance_to(3, TurnStep::End),
            ME.tapped(SPHINX, 0),
            ME.has_cards(Zone::Hand, 2),
        ]),
    SUNSET
        .titled("Sphinx of the Second Sun adds a beginning phase after each of two main phases")
        .interaction(&[ASSAULT])
        .battlefield(P0, &[SPHINX, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            Resolve,
            ME.casts(ASSAULT),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            ME.has_cards(Zone::Hand, 3),
        ]),
];

/// The land is an Island beside its own type until its last flood counter is gone, and the end step
/// untaps what has any counter.
const FLOODED_LANDS: &[Scenario] = &[
    Scenario::new("a flooded Mountain is an Island too until its flood counter is removed")
        .interaction(&[HEXMAGE])
        .battlefield(P0, &[XOLATOYAC, HEXMAGE])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(XOLATOYAC),
            ME.done_attacking(),
            Resolve,
            THEM.counters(MOUNTAIN, CounterKind::Flood, 1),
            THEM.has_subtype(MOUNTAIN, Subtype::Island, true),
            THEM.has_subtype(MOUNTAIN, Subtype::Mountain, true),
            ME.activates(HEXMAGE, 0),
            ME.targets(MOUNTAIN),
            Resolve,
            THEM.counters(MOUNTAIN, CounterKind::Flood, 0),
            THEM.has_subtype(MOUNTAIN, Subtype::Island, false),
            THEM.has_subtype(MOUNTAIN, Subtype::Mountain, true),
        ]),
    Scenario::new("Xolatoyac untaps only its controller's permanents with counters")
        .permanents(
            P0,
            &[
                Permanent::new(XOLATOYAC).tapped(),
                Permanent::new(GROUND)
                    .tapped()
                    .counters(CounterKind::PlusOne, 1),
                Permanent::new(FLIER).tapped(),
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(GROUND)
                .tapped()
                .counters(CounterKind::PlusOne, 1)],
        )
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.tapped(GROUND, 0),
            ME.tapped(FLIER, 1),
            ME.tapped(XOLATOYAC, 1),
            THEM.tapped(GROUND, 1),
        ]),
];

/// A sorcery may be cast in an opponent's end step and in no other step of their turn.
const ONE_STEP_OF_FLASH: &[Scenario] =
    &[
        Scenario::new("Final-Word Phantom's controller casts a sorcery in an opponent's end step")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[PHANTOM, PLAINS])
            .battlefield(P1, &[GROUND])
            .hand(P0, &[SORCERY])
            .library(P0, &[PLAINS; 4])
            .actions(&[
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.casts(SORCERY),
                // Nobody can respond, so it resolves.
                ME.targets(GROUND),
                THEM.controls(GROUND, 0),
                THEM.life(23),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DUTY, ENCHANTED_CREATURE),
    (LIGHTNING, ANOTHER_PLAYER),
    (RITE, NAMED_TOKEN),
    (ADVOKIST, ACCEPTING_PLAYERS),
    (ADVOKIST, LATER_CREATURE),
    (SPHINX, ADDED_BEGINNINGS),
    (XOLATOYAC, FLOODED_LANDS),
    (PHANTOM, ONE_STEP_OF_FLASH),
];
