//! Delayed triggered abilities
//! ([CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)).

use vellum_engine::card::{Castings, FaceIx, ManaColor};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::tokens::LANDER_TOKEN;
use crate::{names, props};

const LANDSEEKER: &str = names::KAV_LANDSEEKER;
const TEFERI: &str = names::TEFERI_HERO_OF_DOMINARIA;

/// A delayed ability an effect made triggers once
/// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)): "A delayed triggered
/// ability will trigger only once--the next time its trigger event occurs--unless it has a
/// stated duration". Its controller taps two Plains for two artifacts and untaps one of them
/// at the first end step. At the second nothing triggers: the other Plains is still tapped
/// and the stack is empty.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("A delayed ability triggers at the next end step and at no later one")
            .permanents(
                P0,
                &[
                    Permanent::new(TEFERI),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                ],
            )
            .hand(P0, &[props::ARTIFACT.card, props::ARTIFACT.card])
            .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .permanents(P1, &[Permanent::new(names::ISLAND)])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                Action::cast(P0, props::ARTIFACT.card),
                Action::Resolve,
                Action::cast(P0, props::ARTIFACT.card),
                Action::Resolve,
                Action::activate(P0, TEFERI, 0),
                Action::Resolve,
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Stack { count: 1 }),
                Action::Resolve,
                Action::choose(P0, DecisionKind::ChooseUpTo, names::PLAINS),
                Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Done),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Stack { count: 0 }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::PLAINS,
                    count: 1,
                }),
            ]),
    ];

const DRAIN: &str = names::MANA_DRAIN;
const WISP: &str = names::FLICKERWISP;
const SKYDIVER: &str = props::THIEF.card;
const MYR: &str = names::GOLD_MYR;

/// The delayed mana ability resolves at the caster's first subsequent main phase, then
/// leaves no ability on the stack at the caster's next turn.
pub const NEXT_MAIN_PHASE: &[Scenario] =
    &[
        Scenario::new("Mana Drain adds mana at only the next main phase")
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::PLAINS])
            .hand(P0, &[props::ARTIFACT.card, DRAIN])
            .library(P0, &[names::ISLAND; 2])
            .battlefield(P1, &[names::ISLAND; 2])
            .hand(P1, &[props::INSTANT.card])
            .actions(&[
                ME.casts(props::ARTIFACT.card),
                ME.passes(),
                THEM.casts(props::INSTANT.card),
                ME.casts(DRAIN),
                ME.targets(props::INSTANT.card),
                Resolve,
                Resolve,
                ME.mana(ManaColor::Colorless, 0),
                advance_to(1, TurnStep::PostcombatMain),
                stack(1),
                Resolve,
                ME.mana(ManaColor::Colorless, 2),
                advance_to(3, TurnStep::PrecombatMain),
                stack(0),
                ME.mana(ManaColor::Colorless, 0),
            ]),
    ];

/// The exiled object is no longer affected by the effect that stole it. It returns
/// untapped under its owner's control at the beginning of the end step.
pub const RETURN_TO_OWNER: &[Scenario] =
    &[
        Scenario::new("The delayed return gives a stolen creature back untapped")
            .interaction(&[MYR])
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .permanents(P1, &[Permanent::new(MYR).tapped()])
            .hand(P0, &[SKYDIVER, WISP])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SKYDIVER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.x(2),
                Resolve,
                Resolve,
                ME.controls(MYR, 1),
                ME.tapped(MYR, 1),
                ME.casts(WISP),
                Resolve,
                ME.targets(MYR),
                Resolve,
                THEM.has(Zone::Exile, MYR, 1),
                ME.controls(MYR, 0),
                THEM.controls(MYR, 0),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                THEM.controls(MYR, 1),
                THEM.tapped(MYR, 0),
                ME.controls(MYR, 0),
                THEM.has(Zone::Exile, MYR, 0),
            ]),
    ];

/// "At the beginning of the end step on your next turn, sacrifice that token." The ability
/// waits through this turn and the other player's, and does nothing to a token that has left
/// ([CR 603.7c]).
///
/// [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c
const YOUR_NEXT_TURN: &[Scenario] = &[
    Scenario::new("a delayed sacrifice waits for the end step of its controller's next turn")
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .hand(P0, &[LANDSEEKER])
        .library(P0, &[names::MOUNTAIN; 3])
        .library(P1, &[names::MOUNTAIN; 3])
        .actions(&[
            ME.casts(LANDSEEKER),
            Resolve,
            Resolve,
            ME.controls(LANDER_TOKEN, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            advance_to(2, TurnStep::End),
            stack(0),
            ME.controls(LANDER_TOKEN, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(LANDER_TOKEN, 0),
        ]),
    Scenario::new("an extra turn is its controller's next turn")
        .interaction(&[names::TIME_WARP])
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .permanents(P0, &[Permanent::new(names::ISLAND); 5])
        .hand(P0, &[LANDSEEKER, names::TIME_WARP])
        .library(P0, &[names::MOUNTAIN; 3])
        .actions(&[
            ME.casts(LANDSEEKER),
            Resolve,
            Resolve,
            ME.casts(names::TIME_WARP),
            ME.targets_player(ME),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(LANDER_TOKEN, 0),
        ]),
    Scenario::new("a delayed sacrifice of a token that has left does nothing")
        .battlefield(P0, &[names::MOUNTAIN; 6])
        .hand(P0, &[LANDSEEKER])
        .library(P0, &[names::MOUNTAIN; 4])
        .library(P1, &[names::MOUNTAIN; 3])
        .actions(&[
            ME.casts(LANDSEEKER),
            Resolve,
            Resolve,
            ME.activates(LANDER_TOKEN, 0),
            Resolve,
            ME.picks_up_to(names::MOUNTAIN),
            ME.controls(LANDER_TOKEN, 0),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(LANDSEEKER, 1),
        ]),
];

const CLONE_SAGA: &str = names::THE_CLONE_SAGA;
const BEARS: &str = names::GRIZZLY_BEARS;
const WATCHWOLF: &str = names::WATCHWOLF;

/// "Choose a card name. Whenever a creature with the chosen name deals combat damage to a player
/// this turn, draw a card." The ability asks each creature its name as it deals the damage
/// ([CR 201.2a](https://yawgatog.com/resources/magic-rules/#R2012a)), and triggers each time
/// until the turn ends
/// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)).
pub const CHOSEN_NAME: &[Scenario] = &[
    Scenario::new("Only creatures with the chosen name draw a card this turn")
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(CLONE_SAGA).counters(CounterKind::Lore, 2),
                Permanent::new(BEARS),
                Permanent::new(BEARS),
                Permanent::new(WATCHWOLF),
            ],
        )
        .library(P0, &[names::ISLAND; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            ME.controls(CLONE_SAGA, 0),
            ME.has_cards(Zone::Hand, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            ME.attacks_with(WATCHWOLF),
            advance_to(3, TurnStep::CombatDamage),
            stack(2),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("A creature with another name draws nothing")
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(CLONE_SAGA).counters(CounterKind::Lore, 2),
                Permanent::new(WATCHWOLF),
            ],
        )
        .library(P0, &[names::ISLAND; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(CLONE_SAGA),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WATCHWOLF),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.has_cards(Zone::Hand, 1),
        ]),
    // See CR 612.8: "That object loses any names it had and has only the specified name."
    Scenario::new("A creature that an effect renamed has lost the chosen name")
        .interaction(&[names::WITNESS_PROTECTION])
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(CLONE_SAGA).counters(CounterKind::Lore, 2),
                Permanent::new(BEARS),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::WITNESS_PROTECTION])
        .library(P0, &[names::ISLAND; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            ME.casts(names::WITNESS_PROTECTION),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const CONDUIT: &str = names::CONDUIT_OF_STORMS;
const MOUNTAIN: &str = names::MOUNTAIN;
const GIANT: &str = names::HILL_GIANT;

/// The conduit attacks alone, unblocked, and its attack trigger resolves.
const CONDUIT_ATTACKS: [Action; 4] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(CONDUIT),
    Resolve,
];

/// "Whenever this creature attacks, add {R} at the beginning of your next main phase this turn."
/// The ability is of the turn it was made in, so one that no main phase follows ends unused
/// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)), and either main phase will
/// do ([CR 505.1](https://yawgatog.com/resources/magic-rules/#R5051)).
pub const NEXT_MAIN_PHASE_THIS_TURN: &[Scenario] = &[
    Scenario::new("Conduit of Storms adds one red mana at the next main phase and at no later one")
        .battlefield(P0, &[CONDUIT])
        .library(P0, &[MOUNTAIN; 3])
        .library(P1, &[MOUNTAIN; 3])
        .actions(&[
            CONDUIT_ATTACKS[0],
            CONDUIT_ATTACKS[1],
            CONDUIT_ATTACKS[2],
            CONDUIT_ATTACKS[3],
            ME.mana(ManaColor::Red, 0),
            advance_to(1, TurnStep::PostcombatMain),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Red, 1),
            advance_to(3, TurnStep::PrecombatMain),
            stack(0),
            ME.mana(ManaColor::Red, 0),
        ]),
    Scenario::new("Conduit of Storms transformed after it attacked still adds red mana")
        .battlefield(
            P0,
            &[CONDUIT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .actions(&[
            CONDUIT_ATTACKS[0],
            CONDUIT_ATTACKS[1],
            CONDUIT_ATTACKS[2],
            // With the attack trigger still on the stack.
            ME.activates(CONDUIT, 1),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("Conduit of Emrakul adds two colorless mana")
        .battlefield(
            P0,
            &[CONDUIT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .actions(&[
            ME.activates(CONDUIT, 1),
            Resolve,
            CONDUIT_ATTACKS[0],
            CONDUIT_ATTACKS[1],
            ME.attacks_with(names::CONDUIT_OF_EMRAKUL),
            CONDUIT_ATTACKS[3],
            advance_to(1, TurnStep::PostcombatMain),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Red, 0),
            ME.mana(ManaColor::Colorless, 2),
        ]),
    Scenario::new("Conduit of Storms adds its mana after it died in combat")
        .battlefield(P0, &[CONDUIT])
        .battlefield(P1, &[GIANT])
        .actions(&[
            CONDUIT_ATTACKS[0],
            CONDUIT_ATTACKS[1],
            CONDUIT_ATTACKS[2],
            CONDUIT_ATTACKS[3],
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, CONDUIT, 1),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Red, 1),
        ]),
    Scenario::new("Conduit of Storms adds mana after each combat it attacks in")
        .interaction(&[names::RELENTLESS_ASSAULT])
        .battlefield(P0, &[CONDUIT, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::RELENTLESS_ASSAULT])
        .actions(&[
            CONDUIT_ATTACKS[0],
            CONDUIT_ATTACKS[1],
            CONDUIT_ATTACKS[2],
            CONDUIT_ATTACKS[3],
            advance_to(1, TurnStep::PostcombatMain),
            Resolve,
            // The Conduit's own mana is the fourth.
            ME.casts(names::RELENTLESS_ASSAULT),
            Resolve,
            ME.mana(ManaColor::Red, 0),
            CONDUIT_ATTACKS[0],
            CONDUIT_ATTACKS[1],
            CONDUIT_ATTACKS[2],
            CONDUIT_ATTACKS[3],
            advance_to(1, TurnStep::PostcombatMain),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Red, 1),
        ]),
    Scenario::new("Conduit of Storms adds no mana on a later turn if its turn ends in combat")
        .interaction(&[names::TIME_STOP])
        .battlefield(P0, &[CONDUIT])
        .library(P0, &[MOUNTAIN; 3])
        .battlefield(P1, &[names::ISLAND; 6])
        .hand(P1, &[names::TIME_STOP])
        .library(P1, &[MOUNTAIN; 3])
        .actions(&[
            CONDUIT_ATTACKS[0],
            CONDUIT_ATTACKS[1],
            THEM.passes(),
            CONDUIT_ATTACKS[2],
            CONDUIT_ATTACKS[3],
            ME.passes(),
            THEM.casts(names::TIME_STOP),
            THEM.has(Zone::Exile, names::TIME_STOP, 1),
            advance_to(3, TurnStep::PrecombatMain),
            stack(0),
            ME.mana(ManaColor::Red, 0),
        ]),
];

const AXE: &str = names::THIRSTING_AXE;
const EQUIPS: u8 = 2;

/// The Axe is attached to the Giant, which attacks alone.
const GIANT_ATTACKS: [Action; 5] = [
    ME.activates(AXE, EQUIPS),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(GIANT),
];

/// "At the beginning of your end step, if equipped creature didn't deal combat damage to a creature
/// this turn, sacrifice it." The creature asked about is the one equipped as the ability would
/// trigger, and again as it resolves
/// ([CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034)), and only damage that was dealt
/// counts ([CR 510.2](https://yawgatog.com/resources/magic-rules/#R5102)).
pub const NO_COMBAT_DAMAGE_TO_A_CREATURE: &[Scenario] = &[
    Scenario::new("Thirsting Axe spares a creature that killed its blocker")
        .battlefield(P0, &[AXE, GIANT, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .actions(&[
            GIANT_ATTACKS[0],
            GIANT_ATTACKS[1],
            GIANT_ATTACKS[2],
            GIANT_ATTACKS[3],
            GIANT_ATTACKS[4],
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::End),
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(0),
            ME.pt(GIANT, 7, 3),
        ]),
    Scenario::new("Thirsting Axe takes a creature that damaged only a player")
        .battlefield(P0, &[AXE, GIANT, MOUNTAIN, MOUNTAIN])
        .actions(&[
            GIANT_ATTACKS[0],
            GIANT_ATTACKS[1],
            GIANT_ATTACKS[2],
            GIANT_ATTACKS[3],
            GIANT_ATTACKS[4],
            advance_to(1, TurnStep::End),
            THEM.life(13),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, GIANT, 1),
            ME.controls(AXE, 1),
        ]),
    Scenario::new("Thirsting Axe takes a creature whose combat damage was prevented")
        .interaction(&[names::GUARD_GOMAZOA])
        .battlefield(P0, &[AXE, GIANT, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[names::GUARD_GOMAZOA])
        .actions(&[
            GIANT_ATTACKS[0],
            GIANT_ATTACKS[1],
            GIANT_ATTACKS[2],
            GIANT_ATTACKS[3],
            GIANT_ATTACKS[4],
            THEM.chooses(DecisionKind::Blocker, names::GUARD_GOMAZOA),
            advance_to(1, TurnStep::End),
            THEM.controls(names::GUARD_GOMAZOA, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, GIANT, 1),
        ]),
    Scenario::new("Thirsting Axe spares a creature that fought before it was equipped")
        .battlefield(P0, &[AXE, GIANT, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .actions(&[
            GIANT_ATTACKS[2],
            GIANT_ATTACKS[3],
            GIANT_ATTACKS[4],
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            GIANT_ATTACKS[0],
            GIANT_ATTACKS[1],
            ME.pt(GIANT, 7, 3),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(GIANT, 1),
        ]),
    Scenario::new("Thirsting Axe takes the creature it moved to after the first one fought")
        .battlefield(
            P0,
            &[
                AXE, GIANT, WATCHWOLF, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(AXE, EQUIPS),
            ME.targets(GIANT),
            Resolve,
            GIANT_ATTACKS[2],
            GIANT_ATTACKS[3],
            GIANT_ATTACKS[4],
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(AXE, EQUIPS),
            ME.targets(WATCHWOLF),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(GIANT, 1),
            ME.has(Zone::Graveyard, WATCHWOLF, 1),
        ]),
    Scenario::new("Thirsting Axe moved to a creature that fought takes nothing as it resolves")
        .interaction(&[names::MAGNETIC_THEFT])
        .battlefield(P0, &[AXE, GIANT, WATCHWOLF, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::MAGNETIC_THEFT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            GIANT_ATTACKS[2],
            GIANT_ATTACKS[3],
            GIANT_ATTACKS[4],
            ME.done_attacking(),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(AXE, EQUIPS),
            ME.targets(WATCHWOLF),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            ME.casts(names::MAGNETIC_THEFT),
            ME.targets(GIANT),
            Resolve,
            ME.pt(GIANT, 7, 3),
            Resolve,
            ME.controls(GIANT, 1),
            ME.controls(WATCHWOLF, 1),
        ]),
    Scenario::new("Thirsting Axe attached to nothing never triggers")
        .battlefield(P0, &[AXE, GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(GIANT, 1),
            ME.controls(AXE, 1),
        ]),
];

const EMISSARY: &str = names::FOUL_EMISSARY;
/// {8}, with emerge {5}{C}{U}.
const RIDDLEKEEPER: &str = names::TWISTED_RIDDLEKEEPER;
const ALTAR: &str = names::ASHNODS_ALTAR;
const HERIGAST: &str = names::HERIGAST_ERUPTING_NULLKITE;
const ISLAND: &str = names::ISLAND;
/// "{T}: Add {C}."
const COLORLESS_LAND: &str = names::GEIER_REACH_SANITARIUM;
const HORROR: &str = "Eldrazi Horror Token";

/// "When you sacrifice this creature while casting a spell with emerge, create a 3/2 colorless
/// Eldrazi Horror creature token." The Emissary may be sacrificed for the emerge cost
/// ([CR 702.119c](https://yawgatog.com/resources/magic-rules/#R702119c)) or for mana while the cost
/// is paid ([CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g)), and the ability is
/// put on the stack above the spell.
pub const SACRIFICED_WHILE_CASTING: &[Scenario] = &[
    Scenario::new("Foul Emissary sacrificed for an emerge cost makes a token before the spell")
        .interaction(&[RIDDLEKEEPER, COLORLESS_LAND])
        .battlefield(P0, &[EMISSARY, COLORLESS_LAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[RIDDLEKEEPER])
        .actions(&[
            Action::Cast {
                player: P0,
                card: RIDDLEKEEPER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.has(Zone::Graveyard, EMISSARY, 1),
            ME.chooses(DecisionKind::TriggerOrder, EMISSARY),
            ME.target_count(0),
            stack(3),
            Resolve,
            Resolve,
            ME.controls(HORROR, 1),
            ME.token_pt(HORROR, 3, 2),
            stack(1),
            Resolve,
            ME.controls(RIDDLEKEEPER, 1),
        ]),
    Scenario::new("Foul Emissary sacrificed for mana while casting a spell with emerge")
        .interaction(&[RIDDLEKEEPER, ALTAR])
        .battlefield(
            P0,
            &[
                EMISSARY, ALTAR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[RIDDLEKEEPER])
        .actions(&[
            ME.casts(RIDDLEKEEPER),
            ME.has(Zone::Graveyard, EMISSARY, 1),
            ME.chooses(DecisionKind::TriggerOrder, EMISSARY),
            ME.target_count(0),
            stack(3),
            Resolve,
            Resolve,
            ME.controls(HORROR, 1),
        ]),
    Scenario::new("Foul Emissary sacrificed for mana before the spell is cast makes nothing")
        .interaction(&[RIDDLEKEEPER, ALTAR])
        .battlefield(
            P0,
            &[
                EMISSARY, ALTAR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[RIDDLEKEEPER])
        .actions(&[
            ME.activates(ALTAR, 0),
            ME.mana(ManaColor::Colorless, 2),
            stack(0),
            ME.casts(RIDDLEKEEPER),
            ME.target_count(0),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(RIDDLEKEEPER, 1),
            ME.controls(HORROR, 0),
        ]),
    Scenario::new("Foul Emissary sacrificed with the cast spell on the stack makes nothing")
        .interaction(&[RIDDLEKEEPER, ALTAR])
        .battlefield(P0, &[EMISSARY, ALTAR])
        .permanents(P0, &[Permanent::new(ISLAND); 8])
        .hand(P0, &[RIDDLEKEEPER])
        .actions(&[
            ME.casts(RIDDLEKEEPER),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            ME.target_count(0),
            stack(2),
            ME.activates(ALTAR, 0),
            ME.has(Zone::Graveyard, EMISSARY, 1),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(HORROR, 0),
        ]),
    Scenario::new("Foul Emissary sacrificed for mana for a spell without emerge makes nothing")
        .interaction(&[ALTAR])
        .battlefield(P0, &[EMISSARY, ALTAR, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GIANT])
        .actions(&[
            ME.casts(GIANT),
            ME.has(Zone::Graveyard, EMISSARY, 1),
            stack(1),
            Resolve,
            ME.controls(GIANT, 1),
            ME.controls(HORROR, 0),
        ]),
    // Foul Emissary's mana value of 3 leaves {R} of Hill Giant's {3}{R}.
    Scenario::new("Foul Emissary sacrificed for an emerge cost that Herigast gives")
        .interaction(&[HERIGAST])
        .battlefield(P0, &[EMISSARY, HERIGAST, MOUNTAIN])
        .hand(P0, &[GIANT])
        .actions(&[
            Action::Cast {
                player: P0,
                card: GIANT,
                face: FaceIx::FRONT,
                costs: Castings::NONE.with_emerge(),
            },
            ME.picks(EMISSARY),
            stack(2),
            Resolve,
            ME.controls(HORROR, 1),
        ]),
    Scenario::new("Foul Emissary sacrificed for mana for a spell that Herigast gives emerge")
        .interaction(&[HERIGAST, ALTAR])
        .battlefield(P0, &[EMISSARY, HERIGAST, ALTAR, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GIANT])
        .actions(&[
            ME.casts(GIANT),
            ME.picks(EMISSARY),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            ME.has(Zone::Graveyard, EMISSARY, 1),
            ME.controls(HERIGAST, 1),
            stack(2),
            Resolve,
            ME.controls(HORROR, 1),
        ]),
];

const ANGEL: &str = names::GUARDIAN_ANGEL;
const BOLT: &str = names::LIGHTNING_BOLT;

/// "Until end of turn, you may pay {1} any time you could cast an instant. If you do, ..." is
/// carried out at once, without the stack
/// ([CR 116.1](https://yawgatog.com/resources/magic-rules/#R1161)), so it is in time for a spell
/// that waits to resolve.
const PAID_ACTION: &[Scenario] =
    &[
        Scenario::new("Guardian Angel's payment prevents damage of a spell on the stack")
            .interaction(&[BOLT])
            .hand(P0, &[ANGEL])
            .battlefield(P0, &[names::PLAINS, names::PLAINS])
            .hand(P1, &[BOLT])
            .battlefield(P1, &[MOUNTAIN])
            .actions(&[
                ME.casts(ANGEL),
                ME.x(0),
                ME.targets_player(ME),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.pays_again(ANGEL),
                stack(1),
                Resolve,
                ME.life(18),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::TEFERI_HERO_OF_DOMINARIA, SCENARIOS),
    (names::MANA_DRAIN, NEXT_MAIN_PHASE),
    (names::FLICKERWISP, RETURN_TO_OWNER),
    (LANDSEEKER, YOUR_NEXT_TURN),
    (CLONE_SAGA, CHOSEN_NAME),
    (CONDUIT, NEXT_MAIN_PHASE_THIS_TURN),
    (AXE, NO_COMBAT_DAMAGE_TO_A_CREATURE),
    (ANGEL, PAID_ACTION),
    (EMISSARY, SACRIFICED_WHILE_CASTING),
];
