//! "As an additional cost to cast this spell, behold a Dragon and exile it" ([CR 701.4a]): the
//! object is beheld and exiled as one payment, and is linked to the spell and to the permanent the
//! spell becomes ([CR 607.2q]).
//!
//! [CR 607.2q]: https://yawgatog.com/resources/magic-rules/#R6072q
//! [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a

use vellum_card::prelude::*;
use vellum_card::{CostPart, SubtypeWords};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::replacement::event::{self, Reason, Sink};
use crate::facade::state::ZoneKey;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile, Slot};

const DRAGON: Filter = Filter::Subtype(Subtype::Dragon);
const RETURNS: Ability = when_leaves(&return_to_hand(exiled_with_this()));

const fn creature_card(subtype: &'static [Subtype], cost: u8) -> Face {
    Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::of(subtype)),
        cost: ManaCost::generic(cost),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static WYRM: CardDef = card("Test Wyrm", &[creature_card(&[Subtype::Dragon], 9)]);
static HUMAN: CardDef = card("Test Human", &[creature_card(&[Subtype::Human], 9)]);

/// A free Dragon: "As an additional cost to cast this spell, behold a Dragon and exile it."
static HERALD: CardDef = card(
    "Test Herald",
    &[Face {
        additional_cost: &[CostPart::behold_and_exile(&DRAGON)],
        abilities: &[RETURNS],
        ..creature_card(&[Subtype::Dragon], 0)
    }],
);

/// The same with another cost beside it: "behold a Dragon and exile it, and sacrifice a creature."
static TYRANT: CardDef = card(
    "Test Tyrant",
    &[Face {
        additional_cost: &[
            CostPart::behold_and_exile(&DRAGON),
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
        abilities: &[RETURNS],
        ..creature_card(&[Subtype::Dragon], 0)
    }],
);

/// [`HERALD`] for {2}.
static DEAR_HERALD: CardDef = card(
    "Test Dear Herald",
    &[Face {
        additional_cost: &[CostPart::behold_and_exile(&DRAGON)],
        abilities: &[RETURNS],
        ..creature_card(&[Subtype::Dragon], 2)
    }],
);

/// "Spells you cast have delve."
static DELVER: CardDef = card(
    "Test Delver",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GrantPayment {
                spells: Filter::Any,
                keyword: Keywords::DELVE,
            },
            when: When::AsUsual,
        })],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &WYRM,
    &HUMAN,
    &HERALD,
    &TYRANT,
    &DEAR_HERALD,
    &DELVER,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (3, "Test Wyrm"),
    (2, "Test Human"),
    (2, "Test Herald"),
    (1, "Test Tyrant"),
    (1, "Test Dear Herald"),
    (1, "Test Delver"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

/// Puts the permanent in `slot` into its owner's graveyard and resolves what that triggers.
fn dies(g: &mut Game, slot: Slot) {
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        slot,
        Zone::Graveyard,
        Reason::Effect,
    )
    .unwrap();
    // The one trigger is put on the stack.
    g.choose(Choice(0));
    g.pass_both();
}

/// The spell itself, an opponent's Dragon and a creature of another type can't pay
/// ([CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h)): "Unpayable costs can't be
/// paid."
#[test]
fn a_spell_needs_another_object_of_the_quality() {
    let mut g = game();
    let herald = g.give(g.me, HERALD.name, Zone::Hand);
    g.give(g.me, HUMAN.name, Zone::Hand);
    g.give(g.me, HUMAN.name, Zone::Battlefield);
    g.give(g.them, WYRM.name, Zone::Battlefield);
    assert!(!g.offers_cast(herald));
    g.give(g.me, WYRM.name, Zone::Hand);
    assert!(g.offers_cast(herald));
}

/// Only the object picked is exiled, before any player has priority, and it is linked to the spell
/// and then to the permanent.
#[test]
fn the_object_beheld_is_exiled_and_linked() {
    for from_hand in [false, true] {
        let mut g = game();
        let herald = g.give(g.me, HERALD.name, Zone::Hand);
        let in_play = g.give(g.me, WYRM.name, Zone::Battlefield);
        let in_hand = g.give(g.me, WYRM.name, Zone::Hand);
        g.s.board().set_known(g.them, in_hand, false);
        let (paid, kept) = if from_hand {
            (in_hand, in_play)
        } else {
            (in_play, in_hand)
        };
        let before = zone(&g, kept);
        g.pick(cast(herald));
        assert_eq!(g.current().prompt.purpose, Purpose::Behold);
        g.pick_object(paid);
        assert_eq!(zone(&g, paid), Zone::Exile);
        assert_eq!(zone(&g, kept), before);
        assert_eq!(g.s.knows(g.them, in_hand), from_hand);
        let linked = |g: &Game| g.s.exiled_with(&g.t, g.s.object_ref(herald));
        assert_eq!(linked(&g).sole(), Some(paid));
        g.pass_both();
        assert_eq!(zone(&g, herald), Zone::Battlefield);
        assert_eq!(linked(&g).sole(), Some(paid));
    }
}

/// A Dragon that leaves for its owner's hand and is exiled again by another spell belongs to that
/// one alone.
#[test]
fn a_card_that_left_exile_is_no_longer_linked() {
    let mut g = game();
    let first = g.give(g.me, HERALD.name, Zone::Hand);
    let wyrm = g.give(g.me, WYRM.name, Zone::Hand);
    g.pick(cast(first));
    g.pass_both();
    let mut sink = Sink::off();
    for to in [Zone::Hand, Zone::Exile] {
        g.s.move_object(&mut sink, wyrm, to, Place::Top).unwrap();
    }
    assert!(g.s.exiled_with(&g.t, g.s.object_ref(first)).is_empty());
    dies(&mut g, first);
    assert_eq!(zone(&g, wyrm), Zone::Exile);
}

/// The card returns to its owner once the permanent has died.
#[test]
fn the_linked_card_returns_to_its_owner() {
    let mut g = game();
    let herald = g.give(g.me, HERALD.name, Zone::Hand);
    let stolen = g.give(g.them, WYRM.name, Zone::Battlefield);
    g.s.board().set_controller(stolen, g.me);
    g.pick(cast(herald));
    assert_eq!(zone(&g, stolen), Zone::Exile);
    g.pass_both();
    dies(&mut g, herald);
    assert_eq!(zone(&g, stolen), Zone::Hand);
    let theirs = g.s.zone(ZoneKey::Of(g.them, Zone::Hand));
    assert!(theirs.contains(stolen));
}

/// Cards exiled by delve that another permanent gave the spell are not linked with it.
#[test]
fn only_the_card_beheld_returns_after_a_granted_delve() {
    let mut g = game();
    g.give(g.me, DELVER.name, Zone::Battlefield);
    for _ in 0..2 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let delved = [HUMAN.name; 2].map(|name| g.give(g.me, name, Zone::Graveyard));
    let wyrm = g.give(g.me, WYRM.name, Zone::Hand);
    let herald = g.give(g.me, DEAR_HERALD.name, Zone::Hand);
    g.pick(cast(herald));
    for card in delved {
        g.pick(Opt::Object(card));
    }
    for slot in [delved[0], delved[1], wyrm] {
        assert_eq!(zone(&g, slot), Zone::Exile);
    }
    g.pass_both();
    dies(&mut g, herald);
    assert_eq!(zone(&g, wyrm), Zone::Hand);
    assert_eq!(delved.map(|slot| zone(&g, slot)), [Zone::Exile; 2]);
}

/// One creature can't pay both parts, and the Dragon that the other part needs is not offered.
#[test]
fn an_object_pays_for_one_part_alone() {
    let mut g = game();
    let tyrant = g.give(g.me, TYRANT.name, Zone::Hand);
    let in_play = g.give(g.me, WYRM.name, Zone::Battlefield);
    assert!(!g.offers_cast(tyrant));
    let in_hand = g.give(g.me, WYRM.name, Zone::Hand);
    assert!(g.offers_cast(tyrant));
    g.pick(cast(tyrant));
    assert_eq!(zone(&g, in_hand), Zone::Exile);
    assert_eq!(zone(&g, in_play), Zone::Graveyard);
}
