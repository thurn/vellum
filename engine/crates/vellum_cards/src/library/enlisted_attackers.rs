//! "Whenever a creature you control attacks, if it enlisted a creature this combat"
//! ([`vellum_card::Filter::EnlistedThisCombat`]), and a raid ability at end of combat that counts
//! the opponents attacked over the whole turn ([`vellum_card::Tally::OpponentsAttacked`]).

use vellum_card::ManaColor;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

/// A 1/4 with enlist: "Whenever a creature you control attacks, if it enlisted a creature this
/// combat, the creature that attacked gains double strike until end of turn. If that creature's
/// power is 4 or greater, draw a card."
const ARADESH: &str = names::ARADESH_THE_FOUNDER;
/// A 3/2 with first strike: "At end of combat on your turn, if you attacked this turn, create a Junk
/// token for each opponent you attacked. Whenever you sacrifice a Junk, add {R}."
const ROSE: &str = names::ROSE_CUTTHROAT_RAIDER;
/// A 2/2 with enlist.
const CAVALIER: &str = names::ARGIVIAN_CAVALIER;
/// "Lightning Bolt deals 3 damage to any target."
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;

/// A 3/3.
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;
const JUNK: &str = "Junk Token";
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;

const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
const TO_END_OF_COMBAT: Action = advance_to(1, TurnStep::EndOfCombat);
const TO_SECOND_MAIN: Action = advance_to(1, TurnStep::PostcombatMain);

/// Puts `card`'s ability on the stack first, so that the other one resolves before it.
const fn first_on_stack(card: &'static str, ability: u8) -> Action {
    ME.answers(DecisionKind::TriggerOrder, Pick::Trigger { card, ability })
}

/// Enlist's own "+X/+0" ability and the one that asks whether the attacker enlisted trigger
/// together, in the order their controller chooses.
const ENLISTED: &[Scenario] = &[
    Scenario::new("Aradesh draws a card once the enlisted creature's power is added")
        .battlefield(P0, &[ARADESH, WATCHWOLF])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ARADESH),
            ME.done_attacking(),
            ME.picks(WATCHWOLF),
            first_on_stack(ARADESH, 1),
            stack(2),
            Resolve,
            ME.pt(ARADESH, 4, 4),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            TO_END_OF_COMBAT,
            THEM.life(12),
        ]),
    Scenario::new("Aradesh draws nothing if its power is still 1 as the ability resolves")
        .battlefield(P0, &[ARADESH, WATCHWOLF])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ARADESH),
            ME.done_attacking(),
            ME.picks(WATCHWOLF),
            first_on_stack(ARADESH, 0),
            stack(2),
            Resolve,
            ME.pt(ARADESH, 1, 4),
            ME.has_cards(Zone::Hand, 0),
            Resolve,
            ME.pt(ARADESH, 4, 4),
            ME.has_cards(Zone::Hand, 0),
            TO_END_OF_COMBAT,
            THEM.life(12),
        ]),
    Scenario::new("An attacker that enlists nothing doesn't gain double strike")
        .battlefield(P0, &[ARADESH, WATCHWOLF])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ARADESH),
            ME.done_attacking(),
            ME.answers(DecisionKind::ChooseObject, Pick::Done),
            stack(0),
            TO_END_OF_COMBAT,
            THEM.life(19),
        ]),
    // The Bears attacked too, and enlisted nothing.
    Scenario::new("Only the attacker that enlisted gains double strike from Aradesh")
        .interaction(&[CAVALIER])
        .battlefield(P0, &[ARADESH, CAVALIER, BEARS])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(CAVALIER),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            ME.picks(ARADESH),
            ME.tapped(ARADESH, 1),
            first_on_stack(ARADESH, 1),
            stack(2),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            TO_END_OF_COMBAT,
            THEM.life(12),
        ]),
    Scenario::new("A creature enlisted in an earlier combat of the turn doesn't count")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[ARADESH, WATCHWOLF, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .library(P0, &[FOREST, FOREST])
        .hand(P0, &[ASSAULT])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ARADESH),
            ME.done_attacking(),
            ME.picks(WATCHWOLF),
            first_on_stack(ARADESH, 1),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            TO_SECOND_MAIN,
            THEM.life(12),
            ME.casts(ASSAULT),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            // The Watchwolf is tapped still, so there is no creature to enlist.
            ME.attacks_with(ARADESH),
            stack(0),
            ME.has_cards(Zone::Hand, 1),
        ]),
    // "It doesn't matter what happens to the enlisted creature after Aradesh's last ability
    // triggers."
    Scenario::new("Aradesh gains double strike after the enlisted creature has died")
        .interaction(&[BOLT])
        .battlefield(P0, &[ARADESH, WATCHWOLF])
        .battlefield(P1, &[MOUNTAIN])
        .library(P0, &[FOREST, FOREST])
        .hand(P1, &[BOLT])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(ARADESH),
            ME.done_attacking(),
            ME.picks(WATCHWOLF),
            first_on_stack(ARADESH, 1),
            stack(2),
            THEM.casts(BOLT),
            THEM.targets(WATCHWOLF),
            Resolve,
            ME.has(Zone::Graveyard, WATCHWOLF, 1),
            // No player has anything left to do, so enlist's ability resolved without a pause.
            stack(1),
            // Its last known power, 3, is added (see CR 608.2h).
            ME.pt(ARADESH, 4, 4),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            TO_END_OF_COMBAT,
            THEM.life(12),
        ]),
    // CR 603.4 and CR 608.2h: the condition is asked again, and the power read, of the creature as it
    // last existed.
    Scenario::new("Aradesh draws a card for a powerful attacker that died after it enlisted")
        .interaction(&[BOLT, CAVALIER])
        .battlefield(P0, &[ARADESH, CAVALIER, WATCHWOLF])
        .battlefield(P1, &[MOUNTAIN])
        .library(P0, &[FOREST, FOREST])
        .hand(P1, &[BOLT])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(CAVALIER),
            ME.done_attacking(),
            ME.picks(WATCHWOLF),
            first_on_stack(ARADESH, 1),
            stack(2),
            Resolve,
            ME.pt(CAVALIER, 5, 2),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(CAVALIER),
            Resolve,
            ME.has(Zone::Graveyard, CAVALIER, 1),
            stack(0),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const HERO: Player = Player(P0);

/// Rose makes a Junk for each opponent attacked in the turn, however often.
const RAIDS: &[Scenario] = &[
    Scenario::new("Rose makes one Junk, and adds {R} as it is sacrificed")
        .battlefield(P0, &[ROSE, BEARS])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ROSE),
            ME.attacks_with(BEARS),
            TO_END_OF_COMBAT,
            stack(1),
            Resolve,
            ME.controls(JUNK, 1),
            TO_SECOND_MAIN,
            ME.activates(JUNK, 0),
            // Rose's ability is above the Junk's, which was activated first.
            stack(2),
            Resolve,
            ME.mana(ManaColor::Red, 1),
            Resolve,
            ME.has(Zone::Exile, FOREST, 1),
        ]),
    Scenario::new("Rose makes no Junk after an attack on a planeswalker alone")
        .battlefield(P0, &[ROSE])
        .battlefield(P1, &[WALKER])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ROSE),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            TO_END_OF_COMBAT,
            // The raid condition is met, but no opponent was attacked.
            stack(1),
            Resolve,
            ME.controls(JUNK, 0),
        ]),
    Scenario::new("Rose makes nothing after a combat without an attack")
        .battlefield(P0, &[ROSE])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.done_attacking(),
            TO_SECOND_MAIN,
            stack(0),
            ME.controls(JUNK, 0),
        ]),
    POD.titled("Rose counts each of two opponents once though both were attacked twice")
        .interaction(&[ADELINE, URZA, REKI, ASSAULT])
        .battlefield(P0, &[ROSE, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, &[FOREST; 4])
        .hand(P0, &[ASSAULT])
        .actions(&[
            TO_COMBAT,
            HERO.passes(),
            HERO.attacks_with(ROSE),
            attacks(HERO, Player(P1)),
            HERO.attacks_with(BEARS),
            attacks(HERO, Player(P2)),
            TO_END_OF_COMBAT,
            stack(1),
            Resolve,
            HERO.controls(JUNK, 2),
            TO_SECOND_MAIN,
            HERO.casts(ASSAULT),
            Resolve,
            TO_COMBAT,
            HERO.passes(),
            HERO.attacks_with(ROSE),
            attacks(HERO, Player(P2)),
            HERO.attacks_with(BEARS),
            attacks(HERO, Player(P1)),
            TO_END_OF_COMBAT,
            stack(1),
            Resolve,
            // Two more, not four.
            HERO.controls(JUNK, 4),
        ]),
];

/// This module's scenarios by the card that has the effect, for [`super::MODULES`].
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ARADESH, ENLISTED), (ROSE, RAIDS)];
