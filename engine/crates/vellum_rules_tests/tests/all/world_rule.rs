//! The world rule ([CR 704.5k]): "If two or more permanents have the supertype world, all except
//! the one that has had the world supertype for the shortest amount of time are put into their
//! owners' graveyards. In the event of a tie for the shortest amount of time, all are put into
//! their owners' graveyards."
//!
//! [CR 704.5k]: https://yawgatog.com/resources/magic-rules/#R7045k

use vellum_card::definition::Shape;
use vellum_card::effect::build::{become_copy, nth_target};
use vellum_card::{
    Ability, CardDef, Cost, Duration, Face, Filter, Keywords, Supertypes, TargetSpec, Types,
};

use super::LAND;
use super::batched_triggers::{
    create_tokens_via_rules, large_game_of, pass_priority, put_card, slots_by_name,
};
use super::cast::{Game, object_index};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const fn enchantment(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: Shape::Single,
        faces,
        tokens: &[],
    }
}

const PLAIN_FACE: Face = Face {
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};
const WORLD_FACE: Face = Face {
    supertypes: Supertypes::WORLD,
    ..PLAIN_FACE
};

static FIRST: CardDef = enchantment("Test First World", &[WORLD_FACE]);
static SECOND: CardDef = enchantment("Test Second World", &[WORLD_FACE]);
static LASTING: CardDef = enchantment(
    "Test Lasting World",
    &[Face {
        keywords: Keywords::INDESTRUCTIBLE,
        ..WORLD_FACE
    }],
);
static PLAIN: CardDef = enchantment("Test Plain Enchantment", &[PLAIN_FACE]);

const TWO_ENCHANTMENTS: &[TargetSpec] =
    &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)); 2];

/// "{T}: Target enchantment becomes a copy of target enchantment until end of turn."
static COPIER: CardDef = enchantment(
    "Test Enchantment Copier",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::TAP)
            .targeting(TWO_ENCHANTMENTS)
            .effect(&const { become_copy(nth_target(0), nth_target(1), Duration::EndOfTurn) })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A card that can create a token that is a world enchantment.
static MAKER: CardDef = CardDef {
    tokens: &[&TOKEN],
    ..enchantment("Test World Maker", &[PLAIN_FACE])
};
static TOKEN: CardDef = enchantment("Test World Token", &[WORLD_FACE]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &FIRST, &SECOND, &LASTING, &PLAIN, &COPIER, &MAKER, &TOKEN,
]);

const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test First World"),
    (4, "Test Second World"),
    (4, "Test Lasting World"),
    (4, "Test Plain Enchantment"),
    (2, "Test Enchantment Copier"),
    (2, "Test World Maker"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Puts a card of each player named onto the battlefield, all of them at the same time.
fn enter<const N: usize>(g: &mut Game, cards: [(Seat, &CardDef); N]) -> [Slot; N] {
    let slots = cards.map(|(player, card)| g.give(player, card.name, Zone::Hand));
    let together: Bitboard<Slot> = slots.iter().copied().collect();
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        together,
        Zone::Battlefield,
        Reason::Effect,
        Entry::default(),
    )
    .unwrap();
    slots
}

/// Checks state-based actions, which come before the next priority, and returns the zone of each
/// of `slots`.
fn zones<const N: usize>(g: &mut Game, slots: [Slot; N]) -> [Zone; N] {
    g.decide();
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
    slots.map(|slot| g.s.object(slot).zone())
}

const STAYS: Zone = Zone::Battlefield;
const GOES: Zone = Zone::Graveyard;

#[test]
fn a_newer_world_permanent_of_another_player_replaces_the_older() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [first, plain] = enter(&mut g, [(me, &FIRST), (me, &PLAIN)]);
    assert_eq!(zones(&mut g, [first, plain]), [STAYS, STAYS]);
    let [second] = enter(&mut g, [(them, &SECOND)]);
    assert_eq!(zones(&mut g, [first, second, plain]), [GOES, STAYS, STAYS]);
    assert!(g.s.graveyard(me).contains(&first));
}

/// It isn't destroyed, so an indestructible one goes too.
#[test]
fn an_indestructible_world_permanent_goes() {
    let mut g = game();
    let me = g.me;
    let [lasting] = enter(&mut g, [(me, &LASTING)]);
    assert_eq!(zones(&mut g, [lasting]), [STAYS]);
    let [second] = enter(&mut g, [(me, &SECOND)]);
    assert_eq!(zones(&mut g, [lasting, second]), [GOES, STAYS]);
}

#[test]
fn world_permanents_that_enter_together_all_go_and_so_does_an_older_one() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [older] = enter(&mut g, [(me, &LASTING)]);
    assert_eq!(zones(&mut g, [older]), [STAYS]);
    let [first, second] = enter(&mut g, [(me, &FIRST), (them, &SECOND)]);
    assert_eq!(zones(&mut g, [older, first, second]), [GOES, GOES, GOES]);
}

/// Two instructions of one spell put them there, with no check of state-based actions between. The
/// first is then attached to something, which gives it a later timestamp but not the supertype anew.
#[test]
fn world_permanents_that_enter_one_after_the_other_do_not_tie() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [plain] = enter(&mut g, [(me, &PLAIN)]);
    let [first] = enter(&mut g, [(me, &FIRST)]);
    let [second] = enter(&mut g, [(them, &SECOND)]);
    let at = |slot| g.s.permanent_at(slot).unwrap();
    let (moved, host) = (at(first), at(plain));
    g.s.attach(moved, host);
    assert!(g.s.object(first).timestamp() > g.s.object(second).timestamp());
    assert_eq!(zones(&mut g, [first, second]), [GOES, STAYS]);
}

#[test]
fn a_copy_has_the_supertype_from_when_it_became_one() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [plain, copier] = enter(&mut g, [(me, &PLAIN), (me, &COPIER)]);
    g.s.board().set_sick(copier, false);
    assert_eq!(zones(&mut g, [plain]), [STAYS]);
    let [world] = enter(&mut g, [(them, &FIRST)]);
    assert_eq!(zones(&mut g, [plain, world]), [STAYS, STAYS]);

    let d = g.decide();
    let activation = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Activate { .. })))
        .expect("the copier's ability is offered");
    g.choose(activation);
    for target in [plain, world] {
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::Target);
        g.choose(object_index(&d, target).expect("an enchantment is a legal target"));
    }
    g.pass_both();
    // The permanent that became a copy entered first, but had the supertype for less time.
    assert_eq!(zones(&mut g, [plain, world]), [STAYS, GOES]);

    // It stops being a copy as the turn ends, so a new world permanent puts nothing into a
    // graveyard.
    while g.s.turn().active() == me || g.s.turn().step() != TurnStep::PrecombatMain {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
    let [second] = enter(&mut g, [(them, &SECOND)]);
    assert_eq!(zones(&mut g, [plain, second]), [STAYS, STAYS]);
}

/// A phased-out permanent is treated as though it didn't exist (see CR 702.26b), and has had the
/// supertype all along once it phases in.
#[test]
fn a_phased_out_world_permanent_counts_only_once_it_phases_in() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [first] = enter(&mut g, [(me, &FIRST)]);
    assert_eq!(zones(&mut g, [first]), [STAYS]);
    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(first)))
        .unwrap();
    let [second] = enter(&mut g, [(them, &SECOND)]);
    assert_eq!(zones(&mut g, [first, second]), [STAYS, STAYS]);
    g.s.phase_in(g.s.phasing_in_for(me)).unwrap();
    assert_eq!(zones(&mut g, [first, second]), [GOES, STAYS]);
}

/// A stack of identical tokens is as many permanents, which got the supertype at the same time.
#[test]
fn a_stack_of_world_tokens_ties_with_itself() {
    for (count, left) in [(1, 1), (3, 0)] {
        let (t, mut s) = large_game_of(&CARDS, DECK);
        put_card(&t, &mut s, Seat::P1, &FIRST, Zone::Battlefield);
        let _ = pass_priority(&t, &mut s);
        create_tokens_via_rules(&t, &mut s, Seat::P0, &TOKEN, count);
        let _ = pass_priority(&t, &mut s);
        assert_eq!(slots_by_name(&t, &s, TOKEN.name), left);
        assert_eq!(slots_by_name(&t, &s, FIRST.name), 0);
    }
}

#[test]
fn only_a_game_with_a_world_card_checks_the_rule() {
    assert!(game().t.can(Capability::WorldRule));
    assert!(!Game::new(Profile::EXACT).t.can(Capability::WorldRule));
}
