//! Dragonlord Kolaghan: a creature or planeswalker spell with the same name as a card in its
//! caster's graveyard ([CR 201.2a], [CR 603.2]).
//!
//! No creature or planeswalker card shares a name with half of a split card, so no scenario casts
//! one.
//!
//! [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
//! [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032

use vellum_engine::card::FaceIx;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Permanent, Player, Resolve, THEM, advance_to};

use super::{BEARS, BOLT, ISLAND, MOUNTAIN};
use crate::names;

const KOLAGHAN: &str = names::DRAGONLORD_KOLAGHAN;
const JACE: &str = names::JACE_BELEREN;
const LURRUS: &str = names::LURRUS_OF_THE_DREAM_DEN;
const CRYPT: &str = names::TORMODS_CRYPT;
const FLOCK: &str = names::MONASTERY_FLOCK;
const ANGLER: &str = names::GURMAG_ANGLER;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

/// The third player.
const OTHER: Player = Player(P2);

/// Player 0 has Kolaghan, and each player has cards to draw. Kolaghan is tapped until player 0's
/// next untap step, so no scenario declares it as an attacker.
const KOLAGHAN_OUT: Scenario = Scenario::setup()
    .permanents(P0, &[Permanent::new(KOLAGHAN).tapped()])
    .library(P0, &[ISLAND; 3])
    .library(P1, &[ISLAND; 3]);

/// "Whenever an opponent casts a creature or planeswalker spell with the same name as a card in
/// their graveyard, that player loses 10 life."
pub(super) const SCENARIOS: &[Scenario] = &[
    KOLAGHAN_OUT
        .titled("an opponent casting a namesake of two cards in their graveyard loses 10 life once")
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .graveyard(P1, &[BEARS, BEARS])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            Resolve,
            THEM.life(10),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.life(10),
        ]),
    KOLAGHAN_OUT
        .titled("a namesake in Kolaghan's controller's graveyard does not count")
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.life(20),
        ]),
    KOLAGHAN_OUT
        .titled("a namesake in another opponent's graveyard does not count")
        .seats(3)
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .library(P2, &[ISLAND; 3])
        .graveyard(P2, &[BEARS])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.life(20),
            OTHER.life(20),
        ]),
    KOLAGHAN_OUT
        .titled("an instant with a namesake in the graveyard costs no life")
        .interaction(&[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .graveyard(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.life(17),
            THEM.life(20),
        ]),
    KOLAGHAN_OUT
        .titled("a planeswalker spell with a namesake in the graveyard costs 10 life")
        .interaction(&[JACE])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[JACE])
        .graveyard(P1, &[JACE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(JACE),
            Resolve,
            THEM.life(10),
            Resolve,
            THEM.controls(JACE, 1),
        ]),
    KOLAGHAN_OUT
        .titled("emptying the graveyard in response does not save the player")
        .interaction(&[CRYPT])
        .battlefield(P0, &[CRYPT])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .graveyard(P1, &[BEARS])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.has_cards(Zone::Graveyard, 0),
            Resolve,
            THEM.life(10),
        ]),
    KOLAGHAN_OUT
        .titled("the only copy cast out of the graveyard has no namesake left there")
        .interaction(&[LURRUS])
        .battlefield(P1, &[LURRUS, FOREST, PLAINS])
        .graveyard(P1, &[BEARS])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.life(20),
        ]),
    KOLAGHAN_OUT
        .titled("a copy cast out of the graveyard matches a second copy there")
        .interaction(&[LURRUS])
        .battlefield(P1, &[LURRUS, FOREST, PLAINS])
        .graveyard(P1, &[BEARS, BEARS])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            Resolve,
            THEM.life(10),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    KOLAGHAN_OUT
        .titled("a spell cast face down has no name to match")
        .interaction(&[FLOCK])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[FLOCK])
        .graveyard(P1, &[FLOCK])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts_face(FLOCK, FaceIx::DOWN),
            Resolve,
            THEM.life(20),
        ]),
    KOLAGHAN_OUT
        .titled("delving away the only namesake as the spell is cast costs no life")
        .interaction(&[ANGLER])
        .battlefield(P1, &[SWAMP; 6])
        .hand(P1, &[ANGLER])
        .graveyard(P1, &[ANGLER])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(ANGLER),
            THEM.has(Zone::Exile, ANGLER, 1),
            Resolve,
            THEM.controls(ANGLER, 1),
            THEM.life(20),
        ]),
    KOLAGHAN_OUT
        .titled("Kolaghan's controller's other creature attacks the turn it is cast")
        .battlefield(P0, &[FOREST, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
];
