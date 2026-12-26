//! What spells cost by their power, "Creature spells you cast with power 4 or greater cost {2}
//! less to cast." ([`vellum_card::Governed::SpellCosts`] with [`vellum_card::Stat::Power`]).
//!
//! The power is the spell's on the stack ([CR 601.2f]), so a characteristic-defining ability
//! ([CR 604.3]) counts, a card that defines its power by its owner's hand doesn't count itself, and
//! counters the creature will enter with don't matter.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const GORECLAW: &str = names::GORECLAW_TERROR_OF_QAL_SISMA;
/// {2}{G}, 4/2.
const GRIZZLY: &str = names::ALPINE_GRIZZLY;
/// {2}{G}, 3/3.
const COURSER: &str = names::CENTAUR_COURSER;
/// {G}{G}{G}{G}{G}, 10/10.
const GIGANTOSAURUS: &str = names::GIGANTOSAURUS;
/// {X}{G}, 0/0 that enters with X +1/+1 counters.
const HYDRA: &str = names::HUNGERING_HYDRA;
/// {2}{G}{G}, with power equal to the number of cards in your hand.
const YETI: &str = names::SYLVAN_YETI;
/// {1}{G}, with power equal to the number of creature cards in your graveyard.
const WURM: &str = names::BONEYARD_WURM;
/// {G}, +3/+3.
const GROWTH: &str = names::GIANT_GROWTH;
const BEARS: &str = props::GREEN_CREATURE.card;
const FOREST: &str = names::FOREST;

const COSTS: &[Scenario] = &[
    Scenario::new("a creature spell with power 4 costs {2} less and one with power 3 does not")
        .interaction(&[GRIZZLY, COURSER])
        .battlefield(P0, &[GORECLAW, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[GRIZZLY, COURSER])
        .actions(&[
            ME.casts(GRIZZLY),
            ME.tapped(FOREST, 1),
            Resolve,
            ME.casts(COURSER),
            ME.tapped(FOREST, 4),
        ]),
    Scenario::new("one Forest offers the creature spell with power 4 alone")
        .interaction(&[GRIZZLY, COURSER])
        .battlefield(P0, &[GORECLAW, FOREST])
        .hand(P0, &[GRIZZLY, COURSER])
        // Passing and the one spell.
        .actions(&[ME.deciding(DecisionKind::Priority, 2), ME.casts(GRIZZLY)]),
    Scenario::new("an opponent's creature spell with power 4 costs as much as ever")
        .interaction(&[GRIZZLY])
        .battlefield(P0, &[GORECLAW])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P1, &[GRIZZLY])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(GRIZZLY),
            THEM.tapped(FOREST, 3),
        ]),
    // See CR 118.7a: a reduction of generic mana leaves colored mana as it is.
    Scenario::new("a creature spell with power 10 and no generic mana costs as much as ever")
        .interaction(&[GIGANTOSAURUS])
        .battlefield(P0, &[GORECLAW, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[GIGANTOSAURUS])
        .actions(&[ME.casts(GIGANTOSAURUS), ME.tapped(FOREST, 5)]),
    Scenario::new("counters that a creature will enter with don't lower the cost of its spell")
        .interaction(&[HYDRA])
        .battlefield(P0, &[GORECLAW, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[HYDRA])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(4),
            ME.tapped(FOREST, 5),
            Resolve,
            ME.pt(HYDRA, 4, 4),
        ]),
    Scenario::new("a spell whose power counts four other cards in hand costs {2} less")
        .interaction(&[YETI, COURSER])
        .battlefield(P0, &[GORECLAW, FOREST, FOREST])
        .hand(P0, &[YETI, COURSER, COURSER, COURSER, COURSER])
        .actions(&[
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(YETI),
            ME.tapped(FOREST, 2),
        ]),
    Scenario::new("a spell whose power counts the hand does not count itself there")
        .interaction(&[YETI, GROWTH])
        .battlefield(P0, &[GORECLAW, FOREST, FOREST, FOREST])
        .hand(P0, &[YETI, YETI, YETI, GROWTH])
        // Three cards would be left in hand, so each Yeti costs {2}{G}{G} and only the instant
        // is offered beside passing.
        .actions(&[ME.deciding(DecisionKind::Priority, 2), ME.casts(GROWTH)]),
    Scenario::new("a spell whose power counts four creature cards in a graveyard costs less")
        .interaction(&[WURM])
        .battlefield(P0, &[GORECLAW, FOREST])
        .graveyard(P0, &[BEARS, BEARS, BEARS, BEARS])
        .hand(P0, &[WURM])
        .actions(&[ME.casts(WURM), ME.tapped(FOREST, 1)]),
];

const ATTACK: &[Scenario] = &[
    Scenario::new("a creature that has power 4 only as the trigger resolves gets the bonus once")
        .interaction(&[GRIZZLY, COURSER, GROWTH])
        .battlefield(P0, &[GORECLAW, GRIZZLY, COURSER, BEARS, FOREST, FOREST])
        .hand(P0, &[GROWTH, GROWTH])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GORECLAW),
            ME.done_attacking(),
            ME.casts(GROWTH),
            ME.targets(COURSER),
            Resolve,
            Resolve,
            ME.pt(GORECLAW, 5, 4),
            ME.pt(GRIZZLY, 5, 3),
            ME.pt(COURSER, 7, 7),
            ME.pt(BEARS, 2, 2),
            // Power 5 now, but the trigger has resolved.
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 5, 5),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(GORECLAW, 4, 3),
            ME.pt(GRIZZLY, 4, 2),
        ]),
    Scenario::new("a creature with the bonus has trample")
        .battlefield(P0, &[GORECLAW])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GORECLAW),
            Resolve,
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
];

/// This module's scenarios by the card that has the abilities, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GORECLAW, COSTS), (GORECLAW, ATTACK)];
