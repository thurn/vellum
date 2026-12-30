//! Who knows a card that was cloaked from a look, exiled face down or turned face up in exile. The oracles compare no
//! knowledge, so these are tests here and not scenarios of the rules library.

use vellum_engine::{Decision, DecisionKind, GameTable, Layout, Seat, Slot, State, TurnStep, Zone};
use vellum_scenario::prelude::{ME, Resolve, THEM, advance_to};
use vellum_scenario::{Action, Assertion, DecisionVisitor, P0, P1, Permanent, Pick, Scenario};

use crate::{CARDS, names, props};

const CREATURE: &str = props::GREEN_CREATURE.card;

/// The state as the last action of `scenario` begins, a pass of priority after what it shows.
fn before_the_last_action(scenario: &Scenario) -> State {
    let mut last = None;
    vellum_scenario::visit(&CARDS, scenario, |_, s, _| last = Some(*s)).unwrap();
    last.expect("an action")
}

fn in_zone(s: &State, zone: Zone) -> Vec<Slot> {
    s.in_zone(zone).fold(Vec::new(), |mut slots, slot| {
        slots.push(slot);
        slots
    })
}

/// Each player who knows each of `cards`, as (you, your opponent).
fn known(s: &State, cards: &[Slot]) -> Vec<(bool, bool)> {
    (cards.iter())
        .map(|&card| (s.knows(Seat::P0, card), s.knows(Seat::P1, card)))
        .collect()
}

/// Connecting the Dots says "You can't look at it." ([CR 406.3]): "Cards “exiled face down” can’t
/// be examined by any player except when instructions allow it."
///
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
#[test]
fn no_player_knows_a_card_connecting_the_dots_exiled() {
    const SCENARIO: Scenario = Scenario::new("Connecting the Dots exiles a card no player sees")
        .battlefield(P0, &[names::CONNECTING_THE_DOTS, CREATURE])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CREATURE),
            Resolve,
            ME.passes(),
        ]);
    let s = before_the_last_action(&SCENARIO);
    assert_eq!(known(&s, &in_zone(&s, Zone::Exile)), [(false, false)]);
}

/// Only the caster of Outrageous Robbery may look at the cards it exiled, not the opponent whose
/// library they came from.
#[test]
fn only_its_caster_knows_the_cards_outrageous_robbery_exiled() {
    const SCENARIO: Scenario =
        Scenario::new("Outrageous Robbery exiles two cards only its caster sees")
            .battlefield(P0, &[names::SWAMP; 4])
            .hand(P0, &[names::OUTRAGEOUS_ROBBERY])
            .library(P1, &[CREATURE, names::ISLAND, names::PLAINS])
            .actions(&[
                ME.casts(names::OUTRAGEOUS_ROBBERY),
                ME.x(2),
                Resolve,
                ME.passes(),
            ]);
    let s = before_the_last_action(&SCENARIO);
    let exiled = in_zone(&s, Zone::Exile);
    assert_eq!(known(&s, &exiled), [(true, false); 2]);
}

/// Only the player whose Dream-Thief's Bandana exiled a card may look at it: neither its owner nor,
/// later, the player who took the Bandana ([CR 406.3]): "once a player is allowed to look at a card
/// exiled face down, that player may continue to look at that card until it leaves the exile zone".
///
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
#[test]
fn only_the_player_who_hit_knows_the_card_dream_thiefs_bandana_exiled() {
    const SCENARIO: Scenario =
        Scenario::new("Dream-Thief's Bandana changes hands after it exiled a card")
            .battlefield(P0, &[names::DREAM_THIEFS_BANDANA, CREATURE, names::SWAMP])
            .battlefield(P1, &[names::ISLAND; 4])
            .hand(P1, &[names::STEAL_ARTIFACT])
            .library(P1, &[CREATURE, names::PLAINS, names::PLAINS])
            .actions(&[
                ME.activates(names::DREAM_THIEFS_BANDANA, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CREATURE),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(names::STEAL_ARTIFACT),
                Resolve,
                THEM.controls(names::DREAM_THIEFS_BANDANA, 1),
                THEM.passes(),
            ]);
    let s = before_the_last_action(&SCENARIO);
    assert_eq!(known(&s, &in_zone(&s, Zone::Exile)), [(true, false)]);
}

/// Once the player who may look at it has left the game, no player may look at the card, which stays
/// exiled, because its owner is still in the game ([CR 800.4a]): "all objects (see rule 109) owned
/// by that player leave the game".
///
/// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
#[test]
fn a_card_dream_thiefs_bandana_exiled_stays_when_the_player_who_hit_leaves() {
    const SCENARIO: Scenario =
        Scenario::new("The controller of Dream-Thief's Bandana leaves a game of three")
            .seats(3)
            .battlefield(P0, &[names::DREAM_THIEFS_BANDANA, CREATURE, names::SWAMP])
            .library(P1, &[CREATURE, names::PLAINS])
            .actions(&[
                ME.activates(names::DREAM_THIEFS_BANDANA, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CREATURE),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                Action::Concede { player: P0 },
                advance_to(2, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Exile, 1),
                THEM.passes(),
            ]);
    let mut seen = KnownInExile::default();
    vellum_scenario::visit_with_layout(&CARDS, &SCENARIO, &mut seen).unwrap();
    assert_eq!(seen.0, [[false; 2]]);
}

/// Which of players 1 and 2 know each card in exile, as the last action begins.
#[derive(Default)]
struct KnownInExile(Vec<[bool; 2]>);

impl DecisionVisitor for KnownInExile {
    fn decision<L: Layout>(&mut self, _: &GameTable, s: &State<L>, _: &Decision<L>) {
        self.0 = s.in_zone(Zone::Exile).fold(Vec::new(), |mut known, card| {
            known.push([Seat::P1, Seat::P2].map(|seat| s.knows(seat, card)));
            known
        });
    }
}

/// A player who looked at cards and cloaked two may look at those, and no one else saw them.
#[test]
fn only_their_controller_knows_the_cards_cloaked_from_a_look() {
    const SCENARIO: Scenario =
        Scenario::new("Hide in Plain Sight cloaks two cards only their controller sees")
            .battlefield(P0, &[names::FOREST; 4])
            .hand(P0, &[names::HIDE_IN_PLAIN_SIGHT])
            .library(P0, &[CREATURE, names::PLAINS, names::ISLAND])
            .actions(&[
                ME.casts(names::HIDE_IN_PLAIN_SIGHT),
                Resolve,
                ME.picks(CREATURE),
                ME.picks(names::PLAINS),
                THEM.passes(),
            ]);
    let s = before_the_last_action(&SCENARIO);
    let cloaked: Vec<Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).face().is_face_down())
        .collect();
    assert_eq!(known(&s, &cloaked), [(true, false); 2]);
}

/// The Creation of Avacyn's first chapter lets only the searcher see the card it exiles
/// ([CR 406.3]): "that player may continue to look at that card until it leaves the exile zone".
/// Once its second chapter has turned the card face up, every player sees it.
///
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
#[test]
fn every_player_knows_the_card_the_creation_of_avacyn_turned_up() {
    const SAGA: Scenario = Scenario::setup()
        .battlefield(P0, &[names::SWAMP; 3])
        .hand(P0, &[names::THE_CREATION_OF_AVACYN])
        .library(P0, &[CREATURE, names::PLAINS, names::PLAINS])
        .library(P1, &[names::PLAINS; 2]);
    const FOUND: Scenario = SAGA
        .titled("The Creation of Avacyn exiles a card only its controller sees")
        .actions(&[
            ME.casts(names::THE_CREATION_OF_AVACYN),
            Resolve,
            Resolve,
            ME.picks(CREATURE),
            THEM.passes(),
        ]);
    const TURNED_UP: Scenario = SAGA
        .titled("The Creation of Avacyn turns up a card every player sees")
        .actions(&[
            ME.casts(names::THE_CREATION_OF_AVACYN),
            Resolve,
            Resolve,
            ME.picks(CREATURE),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.passes(),
        ]);
    let s = before_the_last_action(&FOUND);
    assert_eq!(known(&s, &in_zone(&s, Zone::Exile)), [(true, false)]);
    let s = before_the_last_action(&TURNED_UP);
    assert_eq!(known(&s, &in_zone(&s, Zone::Exile)), [(true, true)]);
}

/// Proliferate puts the second lore counter on The Creation of Avacyn while its first chapter
/// ability waits, so the card which that ability exiles is still face down as the third chapter
/// puts the exiled cards onto the battlefield. It is an instant card ([CR 400.4a]): "If an instant
/// or sorcery card would enter the battlefield, it remains in its previous zone." `XMage` can't
/// play the scenario, and Forge does not put the instant into the hand, so it is no scenario of
/// the rules library.
///
/// [CR 400.4a]: https://yawgatog.com/resources/magic-rules/#R4004a
#[test]
fn a_face_down_instant_stays_off_the_battlefield() {
    const SCENARIO: Scenario =
        Scenario::new("The Creation of Avacyn keeps a face-down instant off the battlefield")
            .interaction(&[
                names::LIGHTNING_BOLT,
                names::STRIONIC_RESONATOR,
                names::VOLT_CHARGE,
            ])
            .battlefield(P0, &[names::SWAMP; 5])
            .permanents(
                P0,
                &[
                    Permanent::new(names::MOUNTAIN),
                    Permanent::new(names::MOUNTAIN),
                    Permanent::new(names::MOUNTAIN),
                    Permanent::new(names::STRIONIC_RESONATOR),
                ],
            )
            .hand(P0, &[names::THE_CREATION_OF_AVACYN, names::VOLT_CHARGE])
            .library(
                P0,
                &[
                    CREATURE,
                    names::LIGHTNING_BOLT,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .library(P1, &[names::PLAINS; 4])
            .actions(&[
                ME.casts(names::THE_CREATION_OF_AVACYN),
                Resolve,
                ME.activates(names::STRIONIC_RESONATOR, 0),
                Resolve,
                Resolve,
                ME.picks(CREATURE),
                ME.casts(names::VOLT_CHARGE),
                ME.targets_player(THEM),
                Resolve,
                ME.picks_up_to(names::THE_CREATION_OF_AVACYN),
                Resolve,
                ME.life(18),
                Resolve,
                ME.picks(names::LIGHTNING_BOLT),
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.yes(),
                ME.controls(CREATURE, 1),
                ME.has(Zone::Hand, names::LIGHTNING_BOLT, 1),
            ]);
    vellum_scenario::visit(&CARDS, &SCENARIO, |_, _, _| ()).unwrap();
}

/// Headliner Scarlett's controller may still look at the card on later turns, though they can no
/// longer play it, and no one else ever saw it ([CR 406.3]): "once a player is allowed to look at a
/// card exiled face down, that player may continue to look at that card until it leaves the exile
/// zone". The rule adds "even if the instruction allowing the player to do so no longer applies."
/// The ruling of February 2, 2024 says that no one can look at the card once the turn ends. It is
/// wrong.
///
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
#[test]
fn headliner_scarlett_lets_its_controller_look_after_the_turn_but_not_play() {
    const fn bolt_is_castable(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: Seat::P0,
            card: names::LIGHTNING_BOLT,
            zone: Zone::Exile,
            available,
        })
    }
    const SCENARIO: Scenario =
        Scenario::new("Headliner Scarlett exiles a card its controller may look at")
            .battlefield(P0, &[names::HEADLINER_SCARLETT, names::MOUNTAIN])
            .library(P0, &[names::LIGHTNING_BOLT; 4])
            .library(P1, &[names::ISLAND; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has_cards(Zone::Exile, 1),
                bolt_is_castable(true),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                // The next upkeep's trigger is still on the stack.
                advance_to(5, TurnStep::Upkeep),
                ME.has_cards(Zone::Exile, 1),
                bolt_is_castable(false),
            ]);
    let s = before_the_last_action(&SCENARIO);
    assert_eq!(known(&s, &in_zone(&s, Zone::Exile)), [(true, false)]);
}
