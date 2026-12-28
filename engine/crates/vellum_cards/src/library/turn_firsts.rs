//! What a card asks of the turn so far: the card types among the spells a player has cast
//! (`vellum_card`'s `Tally::SpellCardTypes`), its first combat phase, its second main phase, and
//! the first time a creature deals combat damage to a player in it. Phases are added and skipped
//! around each.

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const APRIL: &str = names::APRIL_ONEIL_HACKTIVIST;
const RIVALS: &str = names::RAPH_LEO_SIBLING_RIVALS;
const RAPHAEL: &str = names::RAPHAEL_TAG_TEAM_TOUGH;
const MICHELANGELO: &str = names::MICHELANGELO_THE_HEART;
const PIZZA: &str = names::NINJA_PIZZA;
const FOOD: &str = "Food Token";

const CREATURE: &str = props::VANILLA.card;
/// {0}, an artifact creature.
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;
const COUNTERSPELL: &str = props::INSTANT.card;
const TWINCAST: &str = names::TWINCAST;
/// Kindred Instant: "Tarfire deals 2 damage to any target."
const TARFIRE: &str = names::TARFIRE;
/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
/// "Whenever this creature deals combat damage to a player, that player skips their next combat
/// phase."
const ANGEL: &str = names::BLINDING_ANGEL;
/// "Equipped creature has double strike."
const FIRESHRIEKER: &str = names::FIRESHRIEKER;
/// "Creatures you control have haste."
const FERVOR: &str = names::FERVOR;
/// "Exile target creature you control, then return that card to the battlefield under your
/// control."
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// April stays home.
const NO_ATTACK: [Action; 3] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.done_attacking(),
];

const SPELL_TYPES: &[Scenario] = &[
    // Artifact and creature from one spell, and creature again from the next.
    Scenario::new("an artifact creature spell counts as two card types, and a repeated type once")
        .battlefield(P0, &[APRIL, ISLAND, ISLAND])
        .hand(P0, &[ORNITHOPTER, CREATURE])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.casts(ORNITHOPTER),
            Resolve,
            ME.casts(CREATURE),
            Resolve,
            NO_ATTACK[0],
            NO_ATTACK[1],
            NO_ATTACK[2],
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("a countered artifact creature spell still counts as two card types")
        .battlefield(P0, &[APRIL])
        .hand(P0, &[ORNITHOPTER])
        .library(P0, &[ISLAND; 5])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(ORNITHOPTER),
            THEM.casts(COUNTERSPELL),
            ME.controls(ORNITHOPTER, 0),
            NO_ATTACK[0],
            NO_ATTACK[1],
            NO_ATTACK[2],
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    // The opponent's Tarfire is a kindred instant. Its copy is not cast (CR 707.10), so of the two
    // types only instant counts, from Twincast itself.
    Scenario::new("a copy of a spell adds no card type, and neither does an opponent's spell")
        .interaction(&[TWINCAST, TARFIRE])
        .battlefield(P0, &[APRIL, ISLAND, ISLAND])
        .hand(P0, &[TWINCAST])
        .library(P0, &[ISLAND; 5])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[TARFIRE])
        .actions(&[
            THEM.casts(TARFIRE),
            THEM.targets_player(ME),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.life(18),
            THEM.life(18),
            NO_ATTACK[0],
            NO_ATTACK[1],
            NO_ATTACK[2],
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("no spell cast this turn draws no card")
        .battlefield(P0, &[APRIL])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            NO_ATTACK[0],
            NO_ATTACK[1],
            NO_ATTACK[2],
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
        ]),
];

const FIRST_COMBAT: &[Scenario] = &[
    Scenario::new("two attacking creatures untap for one more combat, in which nothing triggers")
        .battlefield(P0, &[RIVALS, CREATURE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RIVALS),
            ME.attacks_with(CREATURE),
            ME.target_count(2),
            ME.targets(RIVALS),
            stack(1),
            Resolve,
            ME.tapped(RIVALS, 0),
            ME.tapped(CREATURE, 0),
            advance_to(1, TurnStep::EndOfCombat),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RIVALS),
            ME.done_attacking(),
            stack(0),
            ME.tapped(RIVALS, 1),
            advance_to(1, TurnStep::PostcombatMain),
        ]),
    // CR 500.11: "To skip a step, phase, or turn is to proceed past it as though it didn't exist."
    Scenario::new("the combat after a skipped one is the first combat phase of the turn")
        .interaction(&[ANGEL, ASSAULT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[RIVALS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ASSAULT])
        .battlefield(P1, &[ANGEL])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(ANGEL),
            advance_to(2, TurnStep::CombatDamage),
            Resolve,
            advance_to(3, TurnStep::PostcombatMain),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RIVALS),
            stack(1),
            Resolve,
            ME.tapped(RIVALS, 0),
        ]),
];

const FIRST_DAMAGE: &[Scenario] = &[
    Scenario::new("Raphael's second strike and his next combat add no further combat")
        .interaction(&[FIRESHRIEKER])
        .battlefield(P0, &[RAPHAEL, CREATURE, FIRESHRIEKER, MOUNTAIN, MOUNTAIN])
        .life(P1, 40)
        .actions(&[
            ME.activates(FIRESHRIEKER, 1),
            ME.targets(RAPHAEL),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RAPHAEL),
            ME.attacks_with(CREATURE),
            advance_to(1, TurnStep::FirstStrikeDamage),
            THEM.life(35),
            stack(1),
            Resolve,
            ME.tapped(RAPHAEL, 0),
            ME.tapped(CREATURE, 0),
            advance_to(1, TurnStep::CombatDamage),
            stack(0),
            advance_to(1, TurnStep::EndOfCombat),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RAPHAEL),
            ME.done_attacking(),
            advance_to(1, TurnStep::FirstStrikeDamage),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(RAPHAEL, 1),
        ]),
    Scenario::new("another creature's combat damage doesn't use up Raphael's first time")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[RAPHAEL, CREATURE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CREATURE),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RAPHAEL),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.tapped(RAPHAEL, 0),
        ]),
    // CR 400.7: "An object that moves from one zone to another becomes a new object".
    Scenario::new("Raphael returned from exile deals combat damage for a first time again")
        .interaction(&[FERVOR, CLOUDSHIFT])
        .battlefield(P0, &[RAPHAEL, FERVOR, PLAINS])
        .hand(P0, &[CLOUDSHIFT])
        .life(P1, 40)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RAPHAEL),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.casts(CLOUDSHIFT),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RAPHAEL),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(30),
            stack(1),
            Resolve,
            ME.tapped(RAPHAEL, 0),
        ]),
];

/// Casts [`ASSAULT`] in the first main phase, which adds a combat and a main phase after it: the
/// second main phase is that one, and the turn's usual one is its third.
const ADDED_MAIN: [Action; 3] = [
    ME.casts(ASSAULT),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
];

const SECOND_MAIN: &[Scenario] = &[
    Scenario::new("Ninja Pizza makes one Food in a turn with three main phases")
        .interaction(&[ASSAULT])
        .battlefield(P0, &[PIZZA, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ASSAULT])
        .actions(&[
            ADDED_MAIN[0],
            ADDED_MAIN[1],
            ADDED_MAIN[2],
            advance_to(1, TurnStep::PostcombatMain),
            stack(1),
            Resolve,
            ME.controls(FOOD, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            advance_to(1, TurnStep::PostcombatMain),
            stack(0),
            advance_to(1, TurnStep::End),
            ME.controls(FOOD, 1),
        ]),
    Scenario::new("a skipped combat leaves the turn its second main phase")
        .interaction(&[ANGEL])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PIZZA])
        .battlefield(P1, &[ANGEL])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(ANGEL),
            advance_to(2, TurnStep::CombatDamage),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            stack(0),
            advance_to(3, TurnStep::PostcombatMain),
            stack(1),
            Resolve,
            ME.controls(FOOD, 1),
        ]),
    Scenario::new("Michelangelo's attack gives a counter and one Food in the second main phase")
        .battlefield(P0, &[MICHELANGELO])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MICHELANGELO),
            advance_to(1, TurnStep::PostcombatMain),
            stack(1),
            Resolve,
            ME.counters(MICHELANGELO, CounterKind::PlusOne, 1),
            ME.controls(FOOD, 1),
        ]),
    // The intervening "if" was false as the second main phase began, and the third is no second one.
    Scenario::new("an attack after the second main phase began is too late for Michelangelo")
        .interaction(&[ASSAULT])
        .battlefield(P0, &[MICHELANGELO, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ASSAULT])
        .actions(&[
            ADDED_MAIN[0],
            ADDED_MAIN[1],
            ADDED_MAIN[2],
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            stack(0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MICHELANGELO),
            advance_to(1, TurnStep::PostcombatMain),
            stack(0),
            ME.counters(MICHELANGELO, CounterKind::PlusOne, 0),
            ME.controls(FOOD, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (APRIL, SPELL_TYPES),
    (RIVALS, FIRST_COMBAT),
    (RAPHAEL, FIRST_DAMAGE),
    (PIZZA, &[SECOND_MAIN[0], SECOND_MAIN[1]]),
    (MICHELANGELO, &[SECOND_MAIN[2], SECOND_MAIN[3]]),
];
