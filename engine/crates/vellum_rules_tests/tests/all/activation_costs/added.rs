//! What another permanent adds to the cost of an activated ability, "Activated abilities of nontoken
//! Rebels cost an additional 'Sacrifice a land' to activate.", and mana for the cards in a chosen
//! opponent's hand.

use vellum_card::definition::card;
use vellum_card::effect::build::{cards_in, gain_life, you};
use vellum_card::{
    Ability, AbilityCost, AbilitySources, Amount, CardDef, Cost, CostPart, Face, Filter, ManaColor,
    ManaSet, ObjectAbility, Players, RuleChange, Subtype, Subtypes, Types, mana,
};

use crate::cast::{Game, index_of, object_index};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, PlayerSet, Profile};

/// "{1}, {T}: You gain 1 life.", "{T}: Add {G}." and "{0}: You gain 2 life."
const REBEL_FACE: Face = Face::EMPTY
    .types(Types::CREATURE)
    .subtypes(Subtypes::of(&[Subtype::Rebel]))
    .power_toughness(1, 1)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::part(&CostPart::sacrifice(Filter::Types(Types::LAND))))
            .effect(&gain_life(you(), 2)),
        Ability::activated(Cost::part(&CostPart::SACRIFICE)).effect(&gain_life(you(), 3)),
    ]);
static REBEL: CardDef = card("Test Rebel", &[REBEL_FACE]);
/// The same abilities of a creature that is a land too.
static REBEL_LAND: CardDef = card(
    "Test Rebel Land",
    &[REBEL_FACE.types(Types::CREATURE.union(Types::LAND))],
);
/// The same abilities of a creature that is no Rebel.
static LOYAL: CardDef = card("Test Loyal", &[REBEL_FACE.subtypes(Subtypes::NONE)]);
static SUPPRESSION: CardDef = card(
    "Test Suppression",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::ability_costs_also(
            AbilityCost::of(AbilitySources::Matching(Filter::All(&[
                Filter::Not(&Filter::Token),
                Filter::Subtype(Subtype::Rebel),
            ]))),
            &CostPart::sacrifice(Filter::Types(Types::LAND)),
        ))])],
);
static PLAIN_LAND: CardDef = card(
    "Test Plain Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])],
);
static OTHER_LAND: CardDef = card("Test Other Land", &[Face::EMPTY.types(Types::LAND)]);
/// "{X}, {T}: You gain 1 life. X is the number of cards in an opponent's hand."
static BARGAIN: CardDef = card(
    "Test Bargain",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::GenericMana(&Amount::Count(&cards_in(
                Zone::Hand,
                &Players::ChosenForCost,
                Filter::Any,
            ))),
            CostPart::TAP,
        ]))
        .effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &REBEL,
    &REBEL_LAND,
    &LOYAL,
    &SUPPRESSION,
    &PLAIN_LAND,
    &OTHER_LAND,
    &BARGAIN,
]);
const DECK: &Decklist = &[
    (6, "Test Rebel"),
    (4, "Test Rebel Land"),
    (4, "Test Loyal"),
    (6, "Test Suppression"),
    (20, "Test Plain Land"),
    (10, "Test Other Land"),
    (4, "Test Bargain"),
];

const fn activation(slot: Slot, ability: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    }
}

/// A game whose player may also activate mana abilities at priority.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::only(me),
        ..Profile::EXACT
    });
    g
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    index_of(&g.current(), opt).is_some()
}

/// The one land there is makes the mana and is then sacrificed, for the opponent's enchantment too.
/// Without a land the ability is not offered, and another creature's ability costs what it says.
#[test]
fn a_rebels_ability_costs_a_land_that_may_make_its_mana_first() {
    let mut g = game();
    let rebel = g.give(g.me, "Test Rebel", Zone::Battlefield);
    let loyal = g.give(g.me, "Test Loyal", Zone::Battlefield);
    g.give(g.them, "Test Suppression", Zone::Battlefield);
    assert!(!offers(&mut g, activation(rebel, 0)), "no mana and no land");
    let land = g.give(g.me, "Test Plain Land", Zone::Battlefield);
    assert!(offers(&mut g, activation(loyal, 0)));
    g.pick(activation(rebel, 0));
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// Two of them ask for two lands, which their player picks and which leave together. Then the rest of
/// the cost still finds a land of its own.
#[test]
fn two_of_them_cost_two_lands_beside_the_abilitys_own() {
    let mut g = game();
    let rebel = g.give(g.me, "Test Rebel", Zone::Battlefield);
    for _ in 0..2 {
        g.give(g.me, "Test Suppression", Zone::Battlefield);
    }
    let lands = [
        g.give(g.me, "Test Plain Land", Zone::Battlefield),
        g.give(g.me, "Test Other Land", Zone::Battlefield),
    ];
    assert!(
        !offers(&mut g, activation(rebel, 2)),
        "it takes three lands"
    );
    let last = g.give(g.me, "Test Rebel Land", Zone::Battlefield);
    assert!(offers(&mut g, activation(rebel, 2)));
    g.pick(activation(rebel, 0));
    let d = g.current();
    assert_eq!(
        (d.player, d.kind, d.len()),
        (g.me, DecisionKind::ChooseObject, 3),
        "{d:?}"
    );
    g.pick_object(lands[1]);
    assert!(object_index(&g.current(), lands[1]).is_none());
    g.pick_object(last);
    assert_eq!(g.s.object(lands[0]).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(lands[1]).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(last).zone(), Zone::Graveyard);
    assert!(g.s.object(rebel).is_tapped());
}

/// A mana ability costs the land too, and no payment uses it without asking.
#[test]
fn a_rebels_mana_ability_costs_a_land() {
    let mut g = game();
    let rebel = g.give(g.me, "Test Rebel", Zone::Battlefield);
    g.give(g.me, "Test Suppression", Zone::Battlefield);
    let bargain = g.give(g.me, "Test Bargain", Zone::Battlefield);
    g.give(g.them, "Test Other Land", Zone::Hand);
    assert!(!offers(&mut g, activation(rebel, 1)));
    let land = g.give(g.me, "Test Other Land", Zone::Battlefield);
    assert!(
        !offers(&mut g, activation(bargain, 0)),
        "no payment sacrifices for mana"
    );
    g.pick(activation(rebel, 1));
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);
    assert!(g.s.object(rebel).is_tapped());
    assert!(offers(&mut g, activation(bargain, 0)), "the mana is there");
}

/// A Rebel that is a land may be the land that is sacrificed, also for its own mana, but not where its
/// own cost sacrifices it already.
#[test]
fn a_rebel_that_is_a_land_may_pay_for_itself() {
    let mut g = game();
    let rebel = g.give(g.me, "Test Rebel Land", Zone::Battlefield);
    g.give(g.me, "Test Suppression", Zone::Battlefield);
    let bargain = g.give(g.me, "Test Bargain", Zone::Battlefield);
    g.give(g.them, "Test Other Land", Zone::Hand);
    assert!(!offers(&mut g, activation(rebel, 3)));
    g.pick(activation(rebel, 1));
    assert_eq!(g.s.object(rebel).zone(), Zone::Graveyard);
    g.pick(activation(bargain, 0));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// With one opponent nothing is asked: X is the cards in their hand, 0 with an empty one.
#[test]
fn mana_for_the_only_opponents_hand_is_not_asked_about() {
    let mut g = game();
    let bargain = g.give(g.me, "Test Bargain", Zone::Battlefield);
    let land = g.give(g.me, "Test Plain Land", Zone::Battlefield);
    for _ in 0..2 {
        g.give(g.them, "Test Other Land", Zone::Hand);
    }
    assert!(!offers(&mut g, activation(bargain, 0)));
    let other = g.give(g.me, "Test Plain Land", Zone::Battlefield);
    g.pick(activation(bargain, 0));
    assert!(g.s.object(land).is_tapped() && g.s.object(other).is_tapped());
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}
