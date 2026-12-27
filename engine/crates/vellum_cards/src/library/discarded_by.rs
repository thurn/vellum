//! Cards that ask about the very card a player discarded: whose of several cards discarded together
//! each was ([`vellum_card::Objects::DiscardedBy`]), and the mana value of the card a payment took.
//! Both are read wherever a replacement effect put the card (see [CR 400.7j]): "If an effect causes
//! an object to move to a public zone, other parts of that effect can find that object."
//!
//! [CR 400.7j]: https://yawgatog.com/resources/magic-rules/#R4007j

use vellum_card::{TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const DREAD: &str = names::CREEPING_DREAD;
const WOLF: &str = names::WOLF_OF_DEVILS_BREACH;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const BEARS: &str = props::GREEN_CREATURE.card;
const ARTIFACT_CREATURE: &str = props::COLORLESS_CREATURE.card;
/// "If a card would be put into an opponent's graveyard from anywhere, exile it instead."
const LEYLINE: &str = names::LEYLINE_OF_THE_VOID;
/// "If a spell or ability an opponent controls causes you to discard this card, put it onto the
/// battlefield instead of putting it into your graveyard. When this creature enters, you gain 4
/// life."
const BALOTH: &str = names::OBSTINATE_BALOTH;
/// "Exile this card from your hand: Add {R}." It costs {2}{R}.
const GUIDE: &str = names::SIMIAN_SPIRIT_GUIDE;
/// {X}{R}.
const X_SPELL: &str = names::BLAZE;

/// The end of the turn before the one of Creeping Dread's controller, whose upkeep comes next.
const fn dread(title: &'static str) -> Scenario {
    Scenario::new(title)
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[DREAD])
}

const DREAD_SCENARIOS: &[Scenario] = &[
    // The ruling of 2016-04-08: a card that shares two card types costs its player 3 life once.
    dread("Creeping Dread takes 3 life from the one opponent whose card matches")
        .seats(3)
        .at(3, P2, TurnStep::End)
        .hand(P0, &[ARTIFACT_CREATURE])
        .hand(P1, &[ARTIFACT_CREATURE])
        .hand(P2, &[ISLAND])
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Graveyard, ARTIFACT_CREATURE, 1),
            THEM.has(Zone::Graveyard, ARTIFACT_CREATURE, 1),
            Player(P2).has(Zone::Graveyard, ISLAND, 1),
            ME.life(20),
            THEM.life(17),
            Player(P2).life(20),
        ]),
    // Two opponents whose cards match each other and not the controller's.
    dread("Creeping Dread compares each opponent's card only with its controller's")
        .seats(3)
        .at(3, P2, TurnStep::End)
        .hand(P0, &[ISLAND])
        .hand(P1, &[BEARS])
        .hand(P2, &[BEARS])
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            ME.life(20),
            THEM.life(20),
            Player(P2).life(20),
        ]),
    dread("Creeping Dread takes no life while its controller has no card to discard")
        .hand(P1, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(20),
            THEM.life(20),
        ]),
    dread("Creeping Dread takes no life from an opponent with no card to discard")
        .hand(P0, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    dread("Creeping Dread compares a card that was exiled instead")
        .interaction(&[LEYLINE])
        .battlefield(P0, &[DREAD, LEYLINE])
        .hand(P0, &[BEARS])
        .hand(P1, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.life(17),
        ]),
    dread("Creeping Dread compares a card that was put onto the battlefield instead")
        .interaction(&[BALOTH])
        .hand(P0, &[BEARS])
        .hand(P1, &[BALOTH])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.controls(BALOTH, 1),
            THEM.life(17),
            Resolve,
            THEM.life(21),
        ]),
];

/// The Wolf about to attack, with two Mountains to pay with, and the Bears to deal damage to.
const fn wolf(title: &'static str) -> Scenario {
    Scenario::new(title)
        .at(3, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[WOLF, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[props::VANILLA.card, BEARS])
}

const WOLF_SCENARIOS: &[Scenario] = &[
    wolf("Wolf of Devil's Breach deals the discarded card's mana value")
        .hand(P0, &[BEARS, ISLAND])
        .actions(&[
            ME.attacks_with(WOLF),
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.tapped(MOUNTAIN, 2),
            THEM.controls(BEARS, 0),
        ]),
    // The ruling of 2016-04-08: "X is considered to be 0", so only {R} counts.
    wolf("Wolf of Devil's Breach reads X as 0 in the discarded card's mana value")
        .interaction(&[X_SPELL])
        .hand(P0, &[X_SPELL])
        .actions(&[
            ME.attacks_with(WOLF),
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, X_SPELL, 1),
            THEM.controls(BEARS, 1),
        ]),
    wolf("Wolf of Devil's Breach reads a discarded card that was exiled instead")
        .interaction(&[LEYLINE])
        .battlefield(P1, &[LEYLINE, props::VANILLA.card, BEARS])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.attacks_with(WOLF),
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, BEARS, 1),
            THEM.controls(BEARS, 0),
        ]),
    // One card can't be both discarded and exiled for mana.
    wolf("Wolf of Devil's Breach asks nothing when the only card in hand must make the mana")
        .interaction(&[GUIDE])
        .battlefield(P0, &[WOLF, MOUNTAIN])
        .battlefield(P1, &[])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .hand(P0, &[GUIDE])
        .actions(&[
            ME.attacks_with(WOLF),
            ME.targets(BEARS),
            Resolve,
            // Nothing is asked before the next step: the payment was not offered.
            advance_to(3, TurnStep::PostcombatMain),
            ME.has(Zone::Hand, GUIDE, 1),
            ME.tapped(MOUNTAIN, 0),
            THEM.controls(BEARS, 1),
        ]),
    wolf("Wolf of Devil's Breach discards another card than the one that must make the mana")
        .interaction(&[GUIDE])
        .battlefield(P0, &[WOLF, MOUNTAIN])
        .hand(P0, &[GUIDE, BEARS, ISLAND])
        .actions(&[
            ME.attacks_with(WOLF),
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Exile, GUIDE, 1),
            ME.tapped(MOUNTAIN, 1),
            THEM.controls(BEARS, 0),
        ]),
    wolf("Wolf of Devil's Breach deals nothing when its controller declines")
        .hand(P0, &[BEARS])
        .actions(&[
            ME.attacks_with(WOLF),
            ME.targets(BEARS),
            Resolve,
            ME.no(),
            ME.has(Zone::Hand, BEARS, 1),
            ME.tapped(MOUNTAIN, 0),
            THEM.controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(DREAD, DREAD_SCENARIOS), (WOLF, WOLF_SCENARIOS)];
