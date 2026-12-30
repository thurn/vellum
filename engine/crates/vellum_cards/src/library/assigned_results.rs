//! A player rolls two dice and chooses which result each of two consecutive instructions reads
//! ([CR 608.2d], [CR 706.6]): Reckless Endeavor and Arcane Endeavor.
//!
//! [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
//! [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066

use vellum_card::{TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::{names, props};

const ENDEAVOR: &str = names::RECKLESS_ENDEAVOR;
const GUIDE: &str = names::PIXIE_GUIDE;
const DWARF: &str = names::BRAZEN_DWARF;
const KNIGHT: &str = names::SILVER_KNIGHT;
const MOUNTAIN: &str = names::MOUNTAIN;
const TREASURE: &str = "Treasure Token";
/// A 2/2 and a 3/3.
const SMALL: &str = props::GREEN_CREATURE.card;
const LARGE: &str = props::GREEN_WHITE_CREATURE.card;

const SETUP: Scenario = Scenario::setup()
    .hand(P0, &[ENDEAVOR])
    .battlefield(P0, &[MOUNTAIN; 7]);

/// The lands that pay for the spell, and `creature`.
const fn lands_and(creature: &'static str) -> [&'static str; 8] {
    let mut cards = [MOUNTAIN; 8];
    cards[7] = creature;
    cards
}

const CAST: Action = ME.casts(ENDEAVOR);

/// Chooses the result `n` of the two.
const fn result(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

const ASSIGNED: &[Scenario] = &[
    SETUP
        .titled("two equal results are assigned without a question")
        .rolls(&[2, 2])
        .battlefield(P1, &[SMALL, LARGE])
        .actions(&[
            CAST,
            Resolve,
            THEM.controls(SMALL, 0),
            THEM.controls(LARGE, 1),
            ME.controls(TREASURE, 2),
        ]),
    SETUP
        .titled("with no creatures the other result still makes Treasures")
        .rolls(&[1, 4])
        .actions(&[
            CAST,
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            result(1),
            ME.controls(TREASURE, 4),
        ]),
    SETUP
        .titled("damage that is all prevented leaves the other result alone")
        .interaction(&[KNIGHT])
        .rolls(&[5, 3])
        .battlefield(P1, &[KNIGHT])
        .actions(&[
            CAST,
            Resolve,
            result(5),
            THEM.controls(KNIGHT, 1),
            ME.controls(TREASURE, 3),
        ]),
    SETUP
        .titled("an ignored die is not one of the results to choose from")
        .interaction(&[GUIDE])
        .rolls(&[1, 2, 6])
        .battlefield(P0, &const { lands_and(GUIDE) })
        .battlefield(P1, &[SMALL])
        .actions(&[
            CAST,
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            result(2),
            THEM.controls(SMALL, 0),
            ME.controls(GUIDE, 1),
            ME.controls(TREASURE, 6),
        ]),
    SETUP
        .titled("what triggers on the two dice waits until both results are used")
        .interaction(&[DWARF])
        .rolls(&[1, 2])
        .battlefield(P0, &const { lands_and(DWARF) })
        .actions(&[
            CAST,
            Resolve,
            result(1),
            ME.controls(TREASURE, 2),
            THEM.life(20),
            stack(1),
            Resolve,
            THEM.life(19),
        ]),
    SETUP
        .titled("a second copy assigns results of its own")
        .hand(P0, &[ENDEAVOR, ENDEAVOR])
        .battlefield(P0, &[MOUNTAIN; 14])
        .rolls(&[2, 1, 3, 2])
        .battlefield(P1, &[SMALL, LARGE])
        .actions(&[
            CAST,
            Resolve,
            result(1),
            THEM.controls(SMALL, 1),
            ME.controls(TREASURE, 2),
            CAST,
            Resolve,
            result(2),
            THEM.controls(SMALL, 0),
            THEM.controls(LARGE, 0),
            ME.controls(TREASURE, 5),
        ]),
    SETUP
        .titled("the damage reaches the creatures of every player at once")
        .seats(3)
        .rolls(&[2, 1])
        .battlefield(P0, &const { lands_and(SMALL) })
        .battlefield(P1, &[SMALL])
        .battlefield(P2, &[SMALL, LARGE])
        .actions(&[
            CAST,
            Resolve,
            result(2),
            ME.controls(SMALL, 0),
            Player(P1).controls(SMALL, 0),
            Player(P2).controls(SMALL, 0),
            Player(P2).controls(LARGE, 1),
            ME.controls(TREASURE, 1),
        ]),
];

const ARCANE: &str = names::ARCANE_ENDEAVOR;
const BLADE: &str = names::DOOM_BLADE;
const BLAZE: &str = names::BLAZE;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;
const IMP: &str = names::STINKWEED_IMP;
const ISLAND: &str = names::ISLAND;
const LAW: &str = names::RULE_OF_LAW;
const THIEF: &str = names::NOTION_THIEF;

const ARCANE_SETUP: Scenario = Scenario::setup()
    .hand(P0, &[ARCANE])
    .battlefield(P0, &[ISLAND; 7])
    .library(P0, &[ISLAND; 9]);

const CAST_ARCANE: Action = ME.casts(ARCANE);

/// Arcane Endeavor draws with one result, and the other limits the spell it offers from the hand
/// that the draw left ([CR 608.2g], [CR 107.3b]).
///
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
/// [CR 107.3b]: https://yawgatog.com/resources/magic-rules/#R1073b
const DRAWN_THEN_CAST: &[Scenario] = &[
    ARCANE_SETUP
        .titled("a card just drawn can be cast within the other result")
        .interaction(&[BOLT])
        .rolls(&[2, 1])
        .library(P0, &[ISLAND, BOLT, ISLAND])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            result(2),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            stack(1),
            ME.has(Zone::Graveyard, ARCANE, 1),
            THEM.life(20),
            Resolve,
            THEM.life(17),
            ME.has_cards(Zone::Hand, 1),
        ]),
    ARCANE_SETUP
        .titled("a spell whose mana value is the other result is offered, and no creature")
        .interaction(&[DIVINATION])
        .rolls(&[1, 3])
        .hand(P0, &[ARCANE, DIVINATION, SMALL])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            result(1),
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 4),
        ]),
    ARCANE_SETUP
        .titled("a spell above the other result is not offered")
        .interaction(&[DIVINATION])
        .rolls(&[3, 2])
        .hand(P0, &[ARCANE, DIVINATION])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            result(3),
            stack(0),
            ME.has(Zone::Hand, DIVINATION, 1),
            ME.has_cards(Zone::Hand, 4),
        ]),
    ARCANE_SETUP
        .titled("a declined spell stays in the hand")
        .interaction(&[BOLT])
        .rolls(&[1, 2])
        .hand(P0, &[ARCANE, BOLT])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            result(1),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            stack(0),
            ME.has(Zone::Hand, BOLT, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    ARCANE_SETUP
        .titled("X is 0 in the spell cast and in its mana value")
        .interaction(&[BLAZE])
        .rolls(&[2, 1])
        .hand(P0, &[ARCANE, BLAZE])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            result(2),
            ME.chooses(DecisionKind::CastOffer, BLAZE),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(20),
            ME.has(Zone::Graveyard, BLAZE, 1),
        ]),
    ARCANE_SETUP
        .titled("a spell with nothing to target is not offered")
        .interaction(&[BLADE])
        .rolls(&[1, 4])
        .hand(P0, &[ARCANE, BLADE])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            result(1),
            stack(0),
            ME.has(Zone::Hand, BLADE, 1),
        ]),
    ARCANE_SETUP
        .titled("a player who can cast no more spells this turn is offered none")
        .interaction(&[BOLT, LAW])
        .rolls(&[1, 4])
        .hand(P0, &[ARCANE, BOLT])
        .battlefield(P1, &[LAW])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            result(1),
            stack(0),
            ME.has(Zone::Hand, BOLT, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    ARCANE_SETUP
        .titled("draws that another player takes leave the other result alone")
        .interaction(&[BOLT, THIEF])
        .rolls(&[2, 1])
        .hand(P0, &[ARCANE, BOLT])
        .battlefield(P1, &[THIEF])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            result(2),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            THEM.has_cards(Zone::Hand, 2),
            ME.has_cards(Zone::Hand, 0),
        ]),
    ARCANE_SETUP
        .titled("a draw replaced by dredge leaves the other result alone")
        .interaction(&[BOLT, IMP])
        .rolls(&[1, 2])
        .hand(P0, &[ARCANE, BOLT])
        .graveyard(P0, &[IMP])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            result(1),
            ME.picks_up_to(IMP),
            ME.has(Zone::Hand, IMP, 1),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    ARCANE_SETUP
        .titled("a second copy cast from the first one assigns results of its own")
        .interaction(&[BOLT])
        .hand(P0, &[ARCANE, ARCANE, BOLT])
        .rolls(&[1, 7, 2, 1])
        .actions(&[
            CAST_ARCANE,
            Resolve,
            result(1),
            ME.chooses(DecisionKind::CastOffer, ARCANE),
            stack(1),
            Resolve,
            result(2),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Graveyard, ARCANE, 2),
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::setup()
        .titled("the other player draws and casts from their own hand")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[BOLT])
        .hand(P1, &[ARCANE, BOLT])
        .battlefield(P1, &[ISLAND; 7])
        .library(P1, &[ISLAND; 3])
        .rolls(&[2, 2])
        .actions(&[
            THEM.casts(ARCANE),
            Resolve,
            THEM.deciding(DecisionKind::CastOffer, 2),
            THEM.chooses(DecisionKind::CastOffer, BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
            ME.has(Zone::Hand, BOLT, 1),
            THEM.has_cards(Zone::Hand, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(ENDEAVOR, ASSIGNED), (ARCANE, DRAWN_THEN_CAST)];
