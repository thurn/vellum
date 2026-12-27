//! Cards that manifest a shuffled pile ([CR 701.40a], [CR 701.24a]), and a look that manifests
//! one card and puts the other on the top or bottom of the library ([CR 701.40a]).
//!
//! [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
//! [CR 701.40a]: https://yawgatog.com/resources/magic-rules/#R70140a

use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const CONSCRIPTION: &str = names::GHASTLY_CONSCRIPTION;
const INFILTRATOR: &str = names::JESKAI_INFILTRATOR;
const WRITE: &str = names::WRITE_INTO_BEING;
const TREASON: &str = names::ACT_OF_TREASON;
const TWIN: &str = names::QUASIDUPLICATE;
const BOLT: &str = names::LIGHTNING_BOLT;
const WRATH: &str = names::WRATH_OF_GOD;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const INSTANT: &str = props::INSTANT.card;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;

/// "Exile all creature cards from target player's graveyard in a face-down pile, shuffle that pile,
/// then manifest those cards."
pub const CONSCRIPTED: &[Scenario] = &[
    Scenario::new("Ghastly Conscription manifests only the opponent's creature cards")
        .battlefield(P0, &[SWAMP; 7])
        .hand(P0, &[CONSCRIPTION])
        .graveyard(P1, &[VANILLA, BEARS, INSTANT])
        .actions(&[
            ME.casts(CONSCRIPTION),
            ME.targets_player(THEM),
            Resolve,
            ME.face_down(VANILLA, 1),
            ME.face_down(BEARS, 1),
            ME.pt(BEARS, 2, 2),
            THEM.has(Zone::Graveyard, INSTANT, 1),
            THEM.has_cards(Zone::Graveyard, 1),
            ME.has_cards(Zone::Exile, 0),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("Ghastly Conscription with no creature card does nothing")
        .battlefield(P0, &[SWAMP; 7])
        .hand(P0, &[CONSCRIPTION])
        .graveyard(P0, &[INSTANT])
        .actions(&[
            ME.casts(CONSCRIPTION),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Graveyard, INSTANT, 1),
            ME.has_cards(Zone::Battlefield, 7),
            stack(0),
        ]),
    Scenario::new("Ghastly Conscription takes the third player's graveyard and no other")
        .seats(3)
        .battlefield(P0, &[SWAMP; 7])
        .hand(P0, &[CONSCRIPTION])
        .graveyard(P1, &[VANILLA])
        .graveyard(P2, &[BEARS])
        .actions(&[
            ME.casts(CONSCRIPTION),
            ME.targets_player(Player(P2)),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.face_down(VANILLA, 0),
            THEM.has(Zone::Graveyard, VANILLA, 1),
        ]),
];

/// "When this creature deals combat damage to a player, exile it and the top card of your library
/// in a face-down pile, shuffle that pile, then manifest those cards."
pub const INFILTRATED: &[Scenario] = &[
    Scenario::new("Jeskai Infiltrator manifests itself and the top card of the library")
        .battlefield(P0, &[INFILTRATOR])
        .library(P0, &[BEARS, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INFILTRATOR),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.life(18),
            ME.face_down(INFILTRATOR, 1),
            ME.face_down(BEARS, 1),
            ME.library_top(&[ISLAND]),
            ME.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("Jeskai Infiltrator with an empty library manifests only itself")
        .battlefield(P0, &[INFILTRATOR])
        .library(P0, &[])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INFILTRATOR),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.face_down(INFILTRATOR, 1),
            ME.has_cards(Zone::Battlefield, 1),
        ]),
    Scenario::new("Jeskai Infiltrator killed with its trigger on the stack manifests one card")
        .interaction(&[BOLT])
        .battlefield(P0, &[INFILTRATOR])
        .library(P0, &[BEARS, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(INFILTRATOR),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            THEM.life(18),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(INFILTRATOR),
            ME.has(Zone::Graveyard, INFILTRATOR, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, INFILTRATOR, 1),
            ME.face_down(BEARS, 1),
            ME.library_top(&[ISLAND]),
        ]),
    // A slot belongs to the player whose deck its card is from, so the stolen card stays its
    // owner's: it dies into their graveyard.
    Scenario::new("a stolen Jeskai Infiltrator is manifested for the thief and stays owned")
        .interaction(&[TREASON, WRATH])
        .battlefield(P0, &[INFILTRATOR])
        .battlefield(
            P1,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .hand(P1, &[TREASON, WRATH])
        .library(P1, &[BEARS, ISLAND])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(TREASON),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(INFILTRATOR),
            advance_to(2, TurnStep::CombatDamage),
            Resolve,
            THEM.face_down(INFILTRATOR, 1),
            THEM.face_down(BEARS, 1),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.casts(WRATH),
            Resolve,
            ME.has(Zone::Graveyard, INFILTRATOR, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("a token Jeskai Infiltrator is exiled for good and the top card is manifested")
        .interaction(&[TWIN])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, INFILTRATOR])
        .hand(P0, &[TWIN])
        .library(P0, &[MOUNTAIN, BEARS, ISLAND, FOREST])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(TWIN),
            Resolve,
            ME.controls(INFILTRATOR, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INFILTRATOR),
            ME.attacks_with(INFILTRATOR),
            ME.chooses(DecisionKind::TriggerOrder, INFILTRATOR),
            advance_to(3, TurnStep::CombatDamage),
            Resolve,
            Resolve,
            THEM.life(16),
            ME.face_down(INFILTRATOR, 1),
            ME.face_down(BEARS, 1),
            ME.face_down(ISLAND, 1),
            ME.controls(INFILTRATOR, 1),
            ME.library_top(&[FOREST]),
            ME.has_cards(Zone::Exile, 0),
        ]),
];

/// "Look at the top two cards of your library. Manifest one of those cards, then put the other on
/// the top or bottom of your library."
pub const WRITTEN: &[Scenario] = &[
    Scenario::new("Write into Being keeps the other card on top")
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[WRITE])
        .library(P0, &[BEARS, VANILLA, FOREST])
        .actions(&[
            ME.casts(WRITE),
            Resolve,
            ME.picks(BEARS),
            ME.yes(),
            ME.face_down(BEARS, 1),
            ME.library_top(&[VANILLA, FOREST]),
            ME.has_cards(Zone::Graveyard, 1),
        ]),
    Scenario::new("Write into Being puts the other card on the bottom")
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[WRITE])
        .library(P0, &[BEARS, VANILLA, FOREST])
        .actions(&[
            ME.casts(WRITE),
            Resolve,
            ME.picks(VANILLA),
            ME.no(),
            ME.face_down(VANILLA, 1),
            ME.library_top(&[FOREST, BEARS]),
        ]),
    Scenario::new("Write into Being manifests the only card with nothing left to place")
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[WRITE])
        .library(P0, &[INSTANT])
        .actions(&[
            ME.casts(WRITE),
            Resolve,
            ME.face_down(INSTANT, 1),
            ME.pt(INSTANT, 2, 2),
            ME.has_cards(Zone::Graveyard, 1),
            stack(0),
        ]),
    Scenario::new("Write into Being with an empty library does nothing")
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[WRITE])
        .library(P0, &[])
        .actions(&[
            ME.casts(WRITE),
            Resolve,
            ME.has_cards(Zone::Battlefield, 3),
            stack(0),
        ]),
    Scenario::new("Write into Being cast by the second player uses their own library")
        .battlefield(P1, &[ISLAND; 3])
        .hand(P1, &[WRITE])
        .library(P1, &[INSTANT, BEARS, FOREST])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(WRITE),
            Resolve,
            THEM.picks(INSTANT),
            THEM.no(),
            THEM.face_down(INSTANT, 1),
            THEM.library_top(&[FOREST, BEARS]),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CONSCRIPTION, CONSCRIPTED),
    (INFILTRATOR, INFILTRATED),
    (WRITE, WRITTEN),
];
