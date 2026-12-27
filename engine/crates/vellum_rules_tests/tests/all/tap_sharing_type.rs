//! "Tap two untapped creatures you control that share a creature type"
//! ([`vellum_card::CostPart::tap_sharing_creature_type`]): when it can be paid, and what each pick
//! is offered.

use vellum_card::definition::card;
use vellum_card::effect::build::{creature, gain_life, you, yours};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Face, Filter, Keywords, ManaColor, ManaCost, ManaSet,
    ObjectAbility, Subtype, Subtypes, Types, mana,
};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::Purpose;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const CREATURE: Face = FREE.types(Types::CREATURE).power_toughness(1, 1);
const YOURS: Filter = Filter::All(&[creature(), yours()]);

/// Artifact. "Tap two untapped creatures you control that share a creature type: You gain 1 life."
static DRUM: CardDef =
    card(
        "Test Drum",
        &[FREE
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::of_parts(&[
                CostPart::tap_sharing_creature_type(YOURS, 2),
            ]))
            .effect(&gain_life(you(), 1))])],
    );
/// Artifact. "Tap two untapped creatures you control: You gain 1 life."
static PLAIN_DRUM: CardDef = card(
    "Test Plain Drum",
    &[FREE
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::of_parts(&[CostPart::tap_n(YOURS, 2)]))
                .effect(&gain_life(you(), 1)),
        ])],
);
/// Artifact. "{1}, Tap two untapped creatures you control that share a creature type: You gain 1
/// life."
static PRICED_DRUM: CardDef = card(
    "Test Priced Drum",
    &[FREE
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::tap_sharing_creature_type(YOURS, 2)],
        ))
        .effect(&gain_life(you(), 1))])],
);
/// An Elf with "{T}: Add {G}."
static MANA_ELF: CardDef = card(
    "Test Mana Elf",
    &[CREATURE
        .subtypes(Subtypes::of(&[Subtype::Elf]))
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);
static ELF: CardDef = card(
    "Test Elf",
    &[CREATURE.subtypes(Subtypes::of(&[Subtype::Elf]))],
);
static ELF_WARRIOR: CardDef = card(
    "Test Elf Warrior",
    &[CREATURE.subtypes(Subtypes::of(&[Subtype::Elf, Subtype::Warrior]))],
);
static GOBLIN_WARRIOR: CardDef = card(
    "Test Goblin Warrior",
    &[CREATURE.subtypes(Subtypes::of(&[Subtype::Goblin, Subtype::Warrior]))],
);
static CHANGELING: CardDef = card(
    "Test Changeling",
    &[CREATURE
        .subtypes(Subtypes::every(Types::CREATURE))
        .keywords(Keywords::CHANGELING)],
);
static TYPELESS: CardDef = card("Test Typeless", &[CREATURE]);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DRUM,
    &PLAIN_DRUM,
    &PRICED_DRUM,
    &MANA_ELF,
    &ELF,
    &ELF_WARRIOR,
    &GOBLIN_WARRIOR,
    &CHANGELING,
    &TYPELESS,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, DRUM.name),
    (2, PLAIN_DRUM.name),
    (2, PRICED_DRUM.name),
    (2, MANA_ELF.name),
    (4, ELF.name),
    (2, ELF_WARRIOR.name),
    (2, GOBLIN_WARRIOR.name),
    (2, CHANGELING.name),
    (2, TYPELESS.name),
];

/// A game in which the starting player has `drum` and each of `creatures`.
fn game(drum: &CardDef, creatures: &[&CardDef]) -> (Game, Opt, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, drum.name, Zone::Battlefield);
    let creatures = (creatures.iter())
        .map(|def| g.give(g.me, def.name, Zone::Battlefield))
        .collect();
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    (g, activate, creatures)
}

fn can_activate(creatures: &[&CardDef]) -> bool {
    let (mut g, activate, _) = game(&DRUM, creatures);
    index_of(&g.current(), activate).is_some()
}

/// The names of the creatures the open pick offers, in order.
fn offered(g: &mut Game) -> Vec<&'static str> {
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::TapCost);
    let mut names: Vec<&str> = (0..d.len())
        .filter_map(|i| d.candidates.object(Choice(i as u16)))
        .map(|slot| g.s.definition_name(&g.t, slot))
        .collect();
    names.sort_unstable();
    names
}

fn tapped(g: &Game, slots: &[Slot]) -> Vec<bool> {
    slots.iter().map(|&s| g.s.object(s).is_tapped()).collect()
}

/// See CR 118.3.
#[test]
fn two_creatures_must_have_a_type_in_common() {
    assert!(can_activate(&[&ELF, &ELF]));
    assert!(can_activate(&[&ELF, &ELF_WARRIOR]));
    assert!(can_activate(&[&GOBLIN_WARRIOR, &ELF_WARRIOR]));
    assert!(!can_activate(&[&ELF, &GOBLIN_WARRIOR]));
    assert!(!can_activate(&[&ELF]));
}

/// A changeling has every creature type (see CR 702.73a), and goes with none that has no type.
#[test]
fn a_changeling_pairs_with_any_type_and_no_type_pairs_with_nothing() {
    assert!(can_activate(&[&CHANGELING, &ELF]));
    assert!(can_activate(&[&CHANGELING, &CHANGELING]));
    assert!(!can_activate(&[&CHANGELING, &TYPELESS]));
    assert!(!can_activate(&[&TYPELESS, &TYPELESS]));
}

/// The first pick is offered only creatures with a partner, and the second only partners of the
/// first. Both are tapped together.
#[test]
fn each_pick_leaves_out_what_cannot_go_with_it() {
    let (mut g, activate, slots) = game(&DRUM, &[&ELF, &ELF_WARRIOR, &GOBLIN_WARRIOR, &TYPELESS]);
    g.pick(activate);
    assert_eq!(
        offered(&mut g),
        [ELF.name, ELF_WARRIOR.name, GOBLIN_WARRIOR.name]
    );
    g.pick_object(slots[1]);
    assert_eq!(offered(&mut g), [ELF.name, GOBLIN_WARRIOR.name]);
    assert_eq!(tapped(&g, &slots), [false; 4]);
    g.pick_object(slots[2]);
    assert_eq!(tapped(&g, &slots), [false, true, true, false]);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

#[test]
fn a_tapped_creature_and_another_players_do_not_count() {
    let (mut g, activate, slots) = game(&DRUM, &[&ELF, &ELF]);
    g.s.board().set_tapped(slots[0], true);
    assert!(index_of(&g.current(), activate).is_none());
    g.give(g.them, ELF.name, Zone::Battlefield);
    assert!(index_of(&g.current(), activate).is_none());
    g.give(g.me, ELF_WARRIOR.name, Zone::Battlefield);
    assert!(index_of(&g.current(), activate).is_some());
}

/// The cost has no {T}, so a creature with summoning sickness pays it (see CR 302.6).
#[test]
fn a_creature_that_came_this_turn_may_be_tapped() {
    let (mut g, activate, slots) = game(&DRUM, &[&ELF, &ELF]);
    for &slot in &slots {
        g.s.board().set_sick(slot, true);
    }
    g.pick(activate);
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(tapped(&g, &slots), [true, true]);
}

/// Each activation takes a pair of its own.
#[test]
fn four_creatures_pay_twice() {
    let (mut g, activate, slots) = game(&DRUM, &[&ELF, &ELF, &GOBLIN_WARRIOR, &GOBLIN_WARRIOR]);
    for _ in 0..2 {
        g.pick(activate);
        while g.current().kind != DecisionKind::Priority {
            g.choose(Choice(0));
        }
    }
    assert_eq!(tapped(&g, &slots), [true; 4]);
    assert!(index_of(&g.current(), activate).is_none());
}

/// A creature that makes the cost's mana is tapped already, so it is none of the pair (see CR 118.3).
#[test]
fn a_creature_taps_for_the_mana_or_as_one_of_the_pair() {
    let offers = |creatures: &[&CardDef]| {
        let (mut g, activate, _) = game(&PRICED_DRUM, creatures);
        index_of(&g.current(), activate).is_some()
    };
    assert!(!offers(&[&MANA_ELF, &ELF]));
    assert!(!offers(&[&MANA_ELF, &ELF, &GOBLIN_WARRIOR]));
    assert!(offers(&[&MANA_ELF, &ELF, &ELF]));
    let (mut g, activate, slots) = game(&PRICED_DRUM, &[&MANA_ELF, &ELF, &ELF_WARRIOR]);
    g.pick(activate);
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(tapped(&g, &slots), [true; 3]);
}

/// A cost that says nothing of types takes any two.
#[test]
fn a_cost_without_the_words_takes_any_two() {
    let (mut g, activate, _) = game(&PLAIN_DRUM, &[&TYPELESS, &ELF, &GOBLIN_WARRIOR]);
    g.pick(activate);
    let d = g.decide();
    assert_eq!(d.len(), 3);
}
