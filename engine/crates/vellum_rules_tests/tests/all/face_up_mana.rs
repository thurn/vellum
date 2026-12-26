//! Mana kept for a morph cost and for the mana cost of a manifested creature (CR 106.6), as
//! "Spend this mana only to cast a face-down creature spell, pay a mana cost to turn a manifested
//! creature face up, or pay a morph cost." says. Tested through decisions with test-only cards,
//! whose costs are generic mana, so that only the restriction keeps the mana from paying.

use vellum_card::{
    Ability, ActionSet, AlsoPays, CardDef, CastingOption, Cost, Face, Filter, LayerSpec, ManaColor,
    ManaCost, ManaRestriction, ManaSet, Modification, Objects, Types, ZoneSet,
};

use super::LAND;
use super::ability_removal::HUMBLE;
use super::cast::{Game, index_of};
use crate::facade::card::FaceIx;
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Memo, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

const ONE: ManaCost = ManaCost::new(1, [0; 6]);
const TWO: ManaCost = ManaCost::new(2, [0; 6]);

static RESTRICTION: ManaRestriction = ManaRestriction {
    cast: Filter::All(&[Filter::FaceDown, Filter::Types(Types::CREATURE)]),
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::MANIFEST_MANA_COST.union(ActionSet::MORPH_COST)),
    rider: None,
};

/// A land with "{T}: Add {C}", its mana kept for face-down creatures.
static SOURCE: CardDef = vellum_card::definition::card(
    "Test Morph Source",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&RESTRICTION)
        ],
        ..Face::EMPTY
    }],
);

/// A 3/3 creature with `cost` and the face-down casting option `casting`.
const fn creature(cost: ManaCost, casting: &'static [CastingOption]) -> Face {
    Face {
        types: Types::CREATURE,
        cost,
        power: Some(3),
        toughness: Some(3),
        casting,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static MEGA: CardDef = vellum_card::definition::card(
    "Test Generic Megamorph",
    &[creature(TWO, &[CastingOption::Megamorph(Cost::mana(ONE))])],
);
/// Its mana cost and its morph cost are the same.
static EVEN_MORPH: CardDef = vellum_card::definition::card(
    "Test Even Morph",
    &[creature(ONE, &[CastingOption::Morph(Cost::mana(ONE))])],
);
static DISGUISER: CardDef = vellum_card::definition::card(
    "Test Generic Disguiser",
    &[creature(TWO, &[CastingOption::Disguise(Cost::mana(ONE))])],
);
/// Its mana cost and its disguise cost are the same.
static EVEN_DISGUISER: CardDef = vellum_card::definition::card(
    "Test Even Disguiser",
    &[creature(ONE, &[CastingOption::Disguise(Cost::mana(ONE))])],
);
static WHITE_MORPH: CardDef = vellum_card::definition::card(
    "Test White Morph",
    &[creature(
        TWO,
        &[CastingOption::Morph(Cost::mana(ManaCost::new(
            0,
            [1, 0, 0, 0, 0, 0],
        )))],
    )],
);
/// "Morph {X}{1}".
static X_MORPH: CardDef = vellum_card::definition::card(
    "Test X Morph",
    &[creature(
        ManaCost::new(9, [0; 6]),
        &[CastingOption::Morph(Cost::mana(ManaCost { x: 1, ..ONE }))],
    )],
);
/// "Morph {1}" on a land, which is a creature only while it is face down.
static MORPH_LAND: CardDef = vellum_card::definition::card(
    "Test Generic Morph Land",
    &[Face {
        types: Types::LAND,
        casting: &[CastingOption::Morph(Cost::mana(ONE))],
        ..Face::EMPTY
    }],
);
/// "All creatures are enchantments and lose all other card types."
static STILLNESS: CardDef = vellum_card::definition::card(
    "Test Stillness",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::SetTypes(Types::ENCHANTMENT)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &SOURCE,
    &MEGA,
    &EVEN_MORPH,
    &DISGUISER,
    &EVEN_DISGUISER,
    &WHITE_MORPH,
    &X_MORPH,
    &MORPH_LAND,
    &STILLNESS,
    &HUMBLE,
]);

/// How a card came to be face down.
#[derive(Clone, Copy)]
enum Way {
    /// A spell cast face down for morph resolved.
    Morphed,
    /// A spell cast face down for disguise resolved.
    Disguised,
    Manifested,
    Cloaked,
}

/// A game in which `name` lies face down beside `sources` copies of [`SOURCE`].
fn game(name: &'static str, way: Way, sources: usize) -> (Game, Slot) {
    let mut g = Game::with(
        &CARDS,
        &[
            (12, LAND.name),
            (4, SOURCE.name),
            (1, name),
            (1, HUMBLE.name),
            (1, STILLNESS.name),
            // Only a game with a card that cloaks or has disguise has permanents with ward.
            (1, DISGUISER.name),
        ],
        Profile::EXACT,
    );
    let me = g.me;
    g.main(me);
    for _ in 0..sources {
        g.give(me, SOURCE.name, Zone::Battlefield);
    }
    let slot = g.give(me, name, Zone::Battlefield);
    let (face, memo) = match way {
        Way::Morphed => (FaceIx::DOWN, Memo::Morphed),
        Way::Disguised => (FaceIx::DOWN_WARD, Memo::Morphed),
        Way::Manifested => (FaceIx::DOWN, Memo::Manifested),
        Way::Cloaked => (FaceIx::DOWN_WARD, Memo::Manifested),
    };
    g.s.board().set_face(slot, face);
    g.s.board().remember(slot, memo).unwrap();
    (g, slot)
}

/// Whether the player may turn `name` up with the mana of `sources` sources alone.
fn turns_up(name: &'static str, way: Way, sources: usize) -> bool {
    let (mut g, slot) = game(name, way, sources);
    offered(&mut g, slot)
}

fn offered(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    index_of(&d, Opt::TurnFaceUp(slot)).is_some()
}

fn plus_ones(g: &Game, slot: Slot) -> u64 {
    vellum_kernel::UnsignedNumber::to_u64(g.s.counters_of(slot, CounterKind::PlusOne))
}

#[test]
fn it_pays_a_morph_cost_however_the_card_came_to_be_face_down() {
    assert!(turns_up(MEGA.name, Way::Morphed, 1));
    assert!(turns_up(MEGA.name, Way::Manifested, 1));
    assert!(turns_up(MEGA.name, Way::Cloaked, 1), "CR 701.58c");
    assert!(turns_up(MORPH_LAND.name, Way::Morphed, 1));
    assert!(!turns_up(MEGA.name, Way::Morphed, 0));
    assert!(
        !turns_up(WHITE_MORPH.name, Way::Morphed, 1),
        "{{C}} is not {{W}}"
    );
}

#[test]
fn it_pays_no_disguise_cost() {
    assert!(!turns_up(DISGUISER.name, Way::Disguised, 1));
    assert!(!turns_up(DISGUISER.name, Way::Disguised, 2));
    assert!(!turns_up(DISGUISER.name, Way::Manifested, 1));
}

#[test]
fn it_pays_the_mana_cost_of_a_manifested_creature_and_of_no_cloaked_one() {
    assert!(turns_up(DISGUISER.name, Way::Manifested, 2));
    assert!(!turns_up(DISGUISER.name, Way::Cloaked, 2));
}

#[test]
fn one_cost_that_turns_a_card_up_two_ways_is_paid_if_either_way_may_be() {
    assert!(turns_up(EVEN_DISGUISER.name, Way::Manifested, 1));
    assert!(!turns_up(EVEN_DISGUISER.name, Way::Cloaked, 1));
    assert!(turns_up(EVEN_MORPH.name, Way::Cloaked, 1));
    // Once it would have lost morph face up, only its mana cost turns it up.
    for (way, pays) in [(Way::Manifested, true), (Way::Cloaked, false)] {
        let (mut g, slot) = game(EVEN_MORPH.name, way, 1);
        g.give(g.me, HUMBLE.name, Zone::Battlefield);
        assert_eq!(offered(&mut g, slot), pays);
    }
}

#[test]
fn it_pays_the_mana_cost_of_no_manifested_permanent_that_is_no_creature() {
    let (mut g, slot) = game(EVEN_DISGUISER.name, Way::Manifested, 1);
    g.give(g.me, STILLNESS.name, Zone::Battlefield);
    assert!(!offered(&mut g, slot));
    let (mut g, slot) = game(EVEN_MORPH.name, Way::Manifested, 1);
    g.give(g.me, STILLNESS.name, Zone::Battlefield);
    assert!(offered(&mut g, slot), "a morph cost asks for no creature");
}

#[test]
fn a_megamorph_card_gets_its_counter_only_for_the_megamorph_cost() {
    for (route, counters) in [(0, 0), (1, 1)] {
        let (mut g, slot) = game(MEGA.name, Way::Manifested, 2);
        g.pick(Opt::TurnFaceUp(slot));
        let d = g.current();
        assert_eq!((d.kind, d.len()), (DecisionKind::PaymentPlan, 2), "{d:?}");
        g.choose(Choice(route));
        while g.current().kind == DecisionKind::PaymentPlan {
            g.choose(Choice(0));
        }
        assert_eq!(g.s.object(slot).face(), FaceIx::FRONT);
        assert_eq!(plus_ones(&g, slot), counters, "CR 702.37b");
    }
}

#[test]
fn it_pays_all_of_a_morph_cost_with_x() {
    let (mut g, slot) = game(X_MORPH.name, Way::Morphed, 3);
    g.pick(Opt::TurnFaceUp(slot));
    let d = g.current();
    assert_eq!((d.kind, d.len()), (DecisionKind::X, 3), "{d:?}");
    g.choose(Choice(2));
    assert_eq!(g.s.object(slot).face(), FaceIx::FRONT);
}
