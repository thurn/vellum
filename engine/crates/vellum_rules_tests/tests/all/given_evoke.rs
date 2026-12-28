//! Evoke that a permanent gives Elemental permanent spells cast from its controller's hand
//! ([CR 702.74a]), and the triggered ability that the permanents those spells become keep.
//!
//! [CR 702.74a]: https://yawgatog.com/resources/magic-rules/#R70274a

use vellum_card::prelude::*;
use vellum_card::{CardDef, CastingKind, ManaCost};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{Castings, FaceIx};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const ELEMENTAL: Subtypes = Subtypes::of(&[Subtype::Elemental]);
/// The cast for the evoke that a rule change gives.
const GIVEN: Castings = Castings::NONE.with_keyed(3);

/// "Elemental permanent spells you cast from your hand gain evoke {0} as you cast them."
static GIVER: CardDef = card(
    "Test Evoke Giver",
    &[Face::EMPTY
        .cost(ManaCost::generic(9))
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_gain_evoke(
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Subtype(Subtype::Elemental),
            ]),
            Zone::Hand,
            ManaCost::NONE,
        ))])
        .grants(&[Ability::evoke()])],
);

const fn elemental(types: Types) -> Face {
    Face::EMPTY
        .cost(ManaCost::generic(7))
        .types(types)
        .subtypes(ELEMENTAL)
        .power_toughness(4, 4)
}

/// A {7} 4/4 Elemental.
static BIG: CardDef = card("Test Big Elemental", &[elemental(Types::CREATURE)]);

/// A {7} 4/4 that is no Elemental.
static OTHER: CardDef = card(
    "Test Big Other",
    &[elemental(Types::CREATURE).subtypes(Subtypes::NONE)],
);

/// A {7} Elemental sorcery.
static RITE: CardDef = card(
    "Test Elemental Rite",
    &[Face::EMPTY
        .cost(ManaCost::generic(7))
        .types(Types::KINDRED.union(Types::SORCERY))
        .subtypes(ELEMENTAL)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 2))])],
);

/// A {7} 4/4 Elemental with evoke {7}.
static PRINTED: CardDef = card(
    "Test Printed Evoke",
    &[elemental(Types::CREATURE)
        .abilities(&[Ability::evoke()])
        .casting(&[CastingOption::Evoke {
            cost: ManaCost::generic(7),
            parts: &[],
        }])],
);

/// "Creatures entering don't cause abilities to trigger."
static QUIET: CardDef = card(
    "Test Given Quiet",
    &[Face::EMPTY
        .cost(ManaCost::generic(9))
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::EnteringCausesNoTriggers(Filter::Types(Types::CREATURE)),
            when: When::AsUsual,
        })])],
);

/// "Copy target creature spell."
static COPIES: CardDef = card(
    "Test Given Spell Copier",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&copy_spell(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &GIVER, &BIG, &OTHER, &RITE, &PRINTED, &QUIET, &COPIES,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, GIVER.name),
    (2, BIG.name),
    (1, OTHER.name),
    (1, RITE.name),
    (1, PRINTED.name),
    (1, QUIET.name),
    (1, COPIES.name),
];

/// A game in which this game's first player controls a permanent that gives evoke.
fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let giver = g.give(g.me, GIVER.name, Zone::Battlefield);
    (g, giver)
}

fn evoke(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: GIVEN,
    }
}

fn offered(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), evoke(slot)).is_some()
}

fn moves(g: &mut Game, slot: Slot, to: Zone) {
    event::move_one(&mut g.s, &g.t, &mut g.x.events, slot, to, Reason::Effect).unwrap();
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

/// Casts the Elemental `def` for the evoke it is given and resolves the spell.
fn evoked(g: &mut Game, def: &CardDef) -> Slot {
    let slot = g.give(g.me, def.name, Zone::Hand);
    g.pick(evoke(slot));
    g.pass_both();
    assert_eq!(zone(g, slot), Zone::Battlefield);
    slot
}

#[test]
fn evoke_is_given_to_matching_permanent_spells_from_their_casters_own_hand() {
    let (mut g, giver) = game();
    let mine = g.give(g.me, BIG.name, Zone::Hand);
    let other = g.give(g.me, OTHER.name, Zone::Hand);
    let rite = g.give(g.me, RITE.name, Zone::Hand);
    let exiled = g.give(g.me, BIG.name, Zone::Exile);
    let theirs = g.give(g.them, BIG.name, Zone::Hand);
    assert!(offered(&mut g, mine));
    for slot in [other, rite, exiled, theirs] {
        assert!(!offered(&mut g, slot), "{slot}");
    }
    g.main(g.them);
    assert!(!offered(&mut g, theirs), "it is for \"you\"");
    g.main(g.me);
    moves(&mut g, giver, Zone::Graveyard);
    assert!(!offered(&mut g, mine));
}

#[test]
fn an_evoked_permanent_is_sacrificed_though_what_gave_it_evoke_has_left() {
    let (mut g, giver) = game();
    let slot = g.give(g.me, BIG.name, Zone::Hand);
    g.pick(evoke(slot));
    moves(&mut g, giver, Zone::Graveyard);
    g.pass_both();
    assert!(g.s.paid(slot, CastingKind::Evoke));
    assert_eq!((zone(&g, slot), g.s.stack().len()), (Zone::Battlefield, 1));
    g.pass_both();
    assert_eq!(zone(&g, slot), Zone::Graveyard);
}

/// The sacrifice is an ability of the permanent that triggers as it enters, so whatever keeps such
/// abilities from triggering keeps the permanent.
#[test]
fn an_evoked_creature_stays_where_entering_causes_no_triggers() {
    let (mut g, _) = game();
    g.give(g.them, QUIET.name, Zone::Battlefield);
    let slot = evoked(&mut g, &BIG);
    assert!(g.s.stack().is_empty());
    assert_eq!(zone(&g, slot), Zone::Battlefield);
}

/// CR 400.7: the permanent that comes back is a new object, with no memory of the cost paid.
#[test]
fn a_permanent_that_left_and_came_back_is_not_sacrificed() {
    let (mut g, _) = game();
    let slot = evoked(&mut g, &BIG);
    assert_eq!(g.s.stack().len(), 1);
    moves(&mut g, slot, Zone::Exile);
    moves(&mut g, slot, Zone::Battlefield);
    g.pass_both();
    assert_eq!(zone(&g, slot), Zone::Battlefield);
    assert!(g.s.stack().is_empty());
}

#[test]
fn a_face_that_prints_evoke_is_sacrificed_once_for_the_one_it_is_given() {
    let (mut g, _) = game();
    let slot = evoked(&mut g, &PRINTED);
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_eq!(zone(&g, slot), Zone::Graveyard);
    assert!(g.s.stack().is_empty());
}

/// CR 707.2: a copy of the spell has no ability that an effect gave the spell, so the token it
/// becomes stays.
#[test]
fn a_copy_of_the_spell_does_not_have_the_evoke_it_was_given() {
    let (mut g, _) = game();
    let slot = g.give(g.me, BIG.name, Zone::Hand);
    let copier = g.give(g.me, COPIES.name, Zone::Hand);
    g.pick(evoke(slot));
    g.pick(cast(copier));
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    assert_eq!(zone(&g, slot), Zone::Graveyard);
    let tokens = (g.s.battlefield().iter()).filter(|&&other| g.s.object(other).is_token());
    assert_eq!(tokens.count(), 1);
}
