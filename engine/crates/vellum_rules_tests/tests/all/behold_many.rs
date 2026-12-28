//! Beholding several objects as one cost ([CR 701.4a]): three Dragons for a flashback cost, and two
//! creatures of a creature type the caster names first, which the spell remembers ([CR 607.2d]).
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
//! [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a

use vellum_card::prelude::*;
use vellum_card::{CostPart, SubtypeWords};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::layout::Small;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::Castings;
use crate::facade::card::Purpose;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile, Slot};

const DRAGON: Filter = Filter::Subtype(Subtype::Dragon);
const CREATURE: Filter = Filter::Types(Types::CREATURE);

const fn creature_card(subtypes: Subtypes, keywords: Keywords) -> Face {
    Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(subtypes),
        cost: ManaCost::generic(2),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        keywords,
        ..Face::EMPTY
    }
}

static WYRM: CardDef = card(
    "Test Wyrm",
    &[creature_card(
        Subtypes::of(&[Subtype::Dragon]),
        Keywords::NONE,
    )],
);
static HUMAN: CardDef = card(
    "Test Human",
    &[creature_card(
        Subtypes::of(&[Subtype::Human]),
        Keywords::NONE,
    )],
);
static CHANGELING: CardDef = card(
    "Test Changeling",
    &[creature_card(
        Subtypes::every(Types::CREATURE),
        Keywords::CHANGELING,
    )],
);

/// A Dragon card that is no creature.
static HOARD: CardDef = card(
    "Test Hoard",
    &[Face {
        types: Types::KINDRED.union(Types::ARTIFACT),
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Dragon])),
        cost: ManaCost::generic(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// {9} sorcery: "You gain 1 life. Flashback—Behold three Dragons."
static FLAME: CardDef = card(
    "Test Flame",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(9),
        has_mana_cost: true,
        casting: &[CastingOption::Flashback {
            cost: ManaCost::NONE,
            parts: &[CostPart::behold_n(&DRAGON, 3)],
        }],
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);

/// A free sorcery: "As an additional cost to cast this spell, you may choose a creature type and
/// behold two creatures of that type. Search your library for a creature card, reveal it, put it
/// into your hand, then shuffle. If this spell's additional cost was paid and the revealed card is
/// the chosen type, put that card onto the battlefield instead of putting it into your hand."
static REUNION: CardDef = card(
    "Test Reunion",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        casting: &[CastingOption::Additional {
            cost: ManaCost::NONE,
            parts: &[CostPart::behold_n_of_a_type(&CREATURE, 2)],
        }],
        abilities: &[Ability::spell().effect(&search(
            you(),
            CREATURE,
            Found::EntersInsteadOfHandIf {
                condition: &Condition::Paid(CastingKind::Additional),
                filter: &Filter::Chosen(ChosenKind::CreatureType),
            },
        ))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &WYRM, &HUMAN, &CHANGELING, &HOARD, &FLAME, &REUNION]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Wyrm"),
    (3, "Test Human"),
    (2, "Test Changeling"),
    (2, "Test Hoard"),
    (1, "Test Flame"),
    (1, "Test Reunion"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

/// The first option of the card in `slot`, which pays its additional or flashback cost.
fn paying(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with(0),
    }
}

/// The creature types the current question offers, by name.
fn types(g: &mut Game) -> Vec<String> {
    let decision = g.current();
    assert_eq!(decision.prompt.purpose, Purpose::CreatureType);
    (0..decision.len())
        .map(|i| {
            let Some(Opt::Number(n)) = decision.candidates.option(Choice(i as u16)) else {
                panic!("a creature type");
            };
            ChosenValue::<Small>::of_number(ChosenKind::CreatureType, n)
                .unwrap()
                .name(&g.t)
        })
        .collect()
}

/// Names the creature type `name`.
fn names(g: &mut Game, name: &str) {
    let at = types(g).iter().position(|offered| offered == name);
    g.choose(Choice(at.expect("a type offered") as u16));
}

/// A flashback cost of three Dragons counts the hand and the battlefield together, and kindred cards
/// that are no creatures. Each object counts once, and none is shown before the last is picked.
#[test]
fn three_different_objects_are_beheld_together() {
    let mut g = game();
    let flame = g.give(g.me, FLAME.name, Zone::Graveyard);
    let in_play = g.give(g.me, WYRM.name, Zone::Battlefield);
    let in_hand = g.give(g.me, HOARD.name, Zone::Hand);
    g.s.board().set_known(g.them, in_hand, false);
    g.give(g.them, WYRM.name, Zone::Battlefield);
    g.give(g.me, HUMAN.name, Zone::Hand);
    assert!(!g.offers_cast(flame), "two Dragons are too few");
    let other = g.give(g.me, CHANGELING.name, Zone::Hand);
    let spare = g.give(g.me, WYRM.name, Zone::Hand);
    g.s.board().set_known(g.them, other, false);
    g.s.board().set_known(g.them, spare, false);
    g.pick(paying(flame));
    let asked = g.current();
    assert_eq!(
        (asked.prompt.purpose, asked.prompt.most),
        (Purpose::Behold, 3)
    );
    assert_eq!(asked.object_candidates().count(), 4);
    g.pick_object(in_hand);
    let asked = g.current();
    assert_eq!(asked.prompt.most, 2);
    assert!(asked.object_candidates().all(|slot| slot != in_hand));
    assert!(!g.s.knows(g.them, in_hand), "nothing is revealed yet");
    g.pick_object(in_play);
    g.pick_object(other);
    for (slot, shown) in [(in_hand, true), (other, true), (spare, false)] {
        assert_eq!(zone(&g, slot), Zone::Hand);
        assert_eq!(g.s.knows(g.them, slot), shown);
    }
    assert_eq!(zone(&g, in_play), Zone::Battlefield);
    g.pass_both();
    assert_eq!(zone(&g, flame), Zone::Exile);
}

/// Only a type that two creatures share is offered, a changeling has every type, and a kindred card
/// that is no creature counts for none.
#[test]
fn a_type_needs_two_creatures_that_have_it() {
    let mut g = game();
    let reunion = g.give(g.me, REUNION.name, Zone::Hand);
    let wyrm = g.give(g.me, WYRM.name, Zone::Battlefield);
    g.give(g.me, HUMAN.name, Zone::Hand);
    g.give(g.me, HOARD.name, Zone::Hand);
    assert!(
        index_of(&g.current(), paying(reunion)).is_none(),
        "no two creatures share a type"
    );
    let changeling = g.give(g.me, CHANGELING.name, Zone::Hand);
    g.pick(paying(reunion));
    let offered = types(&mut g);
    assert!(offered.contains(&"Dragon".to_owned()), "{offered:?}");
    assert!(offered.contains(&"Human".to_owned()), "{offered:?}");
    // The game's cards name no other type, and no type of theirs is offered too, which nothing but
    // the changeling has.
    assert_eq!(offered.len(), 2, "{offered:?}");
    names(&mut g, "Dragon");
    let asked = g.current();
    let able: Vec<Slot> = asked.object_candidates().collect();
    assert_eq!(able.len(), 2);
    assert!(able.contains(&wyrm) && able.contains(&changeling));
}

/// Casts the spell, with its cost paid if `paid` by naming Dragon, and finds `found`.
fn reunites(paid: bool, found: &'static str) -> Zone {
    let mut g = game();
    let reunion = g.give(g.me, REUNION.name, Zone::Hand);
    for name in [WYRM.name, WYRM.name, HUMAN.name, HUMAN.name] {
        g.give(g.me, name, Zone::Hand);
    }
    g.pick(if paid { paying(reunion) } else { cast(reunion) });
    if paid {
        names(&mut g, "Dragon");
    }
    while g.current().prompt.purpose == Purpose::Behold {
        let slot = g.current().object_candidates().next().unwrap();
        g.pick_object(slot);
    }
    g.pass_both();
    // Of the cards alike in the library, one is offered.
    let decision = g.decide();
    let card = (0..decision.len())
        .filter_map(|i| match decision.candidates.option(Choice(i as u16)) {
            Some(Opt::Object(slot)) => Some(slot),
            _ => None,
        })
        .find(|&slot| g.s.definition_name(&g.t, slot) == found)
        .expect("the card is offered");
    g.pick(Opt::Object(card));
    zone(&g, card)
}

/// Any creature card may be found, and only one of the chosen type enters, if the cost was paid.
#[test]
fn a_found_card_enters_only_if_it_is_the_type_paid_for() {
    assert_eq!(reunites(true, WYRM.name), Zone::Battlefield);
    assert_eq!(reunites(true, CHANGELING.name), Zone::Battlefield);
    assert_eq!(reunites(true, HUMAN.name), Zone::Hand);
    assert_eq!(reunites(false, WYRM.name), Zone::Hand);
    assert_eq!(reunites(false, CHANGELING.name), Zone::Hand);
}
