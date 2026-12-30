//! Costs and limits that a count sets: a Swamp sacrificed for each black mana symbol of a spell or an
//! activated ability (`SpellCost::PartPerSymbol`, `CostedAbilities::WithSymbols`), an X that the text of
//! a spell defines (`Governed::SpellXIs`), and "Activate no more times each turn than the number of
//! Swamps you control" (`Limit::EachTurnUpToAmount`).

use vellum_card::definition::card;
use vellum_card::effect::build::{cards_in, gain_life, permanents, target, you};
use vellum_card::{
    Ability, AbilityCost, AbilitySources, Amount, CardDef, CastingOption, Cost, CostPart,
    CounterKind, DividedTotal, Effect, Face, Filter, ManaColor, ManaCost, ManaSet, ObjectAbility,
    Players, RuleChange, SpecIx, SpellCost, Subtype, Subtypes, TargetKind, TargetSpec, Types, Zone,
    ZoneSet, mana,
};

use super::cast::{Game, cast, index_of};
use crate::facade::card::{Castings, FaceIx};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, PlayerSet, Profile};

const SWAMP_PART: CostPart = CostPart::sacrifice(Filter::Subtype(Subtype::Swamp));

/// Drought's two rules.
static DEARTH: CardDef = card(
    "Test Dearth",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::Any,
            SpellCost::PartPerSymbol(&SWAMP_PART, ManaColor::Black),
        )),
        Ability::rule_change(&RuleChange::ability_costs_also(
            AbilityCost::of(AbilitySources::Any).for_each_symbol(ManaColor::Black),
            &SWAMP_PART,
        )),
    ])],
);
static SWAMP: CardDef = card(
    "Test Swamp",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Swamp]))
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])],
);
/// Black and blue mana from no Swamp.
static PIT: CardDef = card(
    "Test Pit",
    &[Face::EMPTY.types(Types::LAND).abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
    ])],
);
/// "{T}, Sacrifice an enchantment: Add {B}."
static ALTAR: CardDef = card(
    "Test Altar",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of(
                ManaCost::NONE,
                &[
                    CostPart::TAP,
                    CostPart::sacrifice(Filter::Types(Types::ENCHANTMENT)),
                ],
            ),
            ManaSet::one(ManaColor::Black),
        )])],
);

/// "You gain 1 life."
const GAINS: [Ability; 1] = [Ability::spell().effect(&gain_life(you(), 1))];

const fn instant(cost: ManaCost) -> Face {
    Face {
        types: Types::INSTANT,
        cost,
        has_mana_cost: true,
        abilities: &GAINS,
        ..Face::EMPTY
    }
}
static TWO_BLACK: CardDef = card("Test Two Black", &[instant(mana("{B}{B}"))]);
static HYBRID: CardDef = card("Test Hybrid", &[instant(mana("{U/B}"))]);
static ONE_ANY: CardDef = card("Test One Any", &[instant(mana("{1}"))]);
/// "{B}. As an additional cost to cast this spell, sacrifice a land."
static OFFERING: CardDef = card(
    "Test Offering",
    &[Face {
        additional_cost: &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ..instant(mana("{B}"))
    }],
);
/// "{B}. As an additional cost to cast this spell, sacrifice X lands."
static CLEARING: CardDef = card(
    "Test Clearing",
    &[Face {
        additional_cost: &[CostPart::sacrifice_x(Filter::Types(Types::LAND))],
        ..instant(mana("{B}"))
    }],
);
/// "{B}. Rather than pay this spell's mana cost, you may pay 1 life."
static DEFERRED: CardDef = card(
    "Test Deferred",
    &[Face {
        casting: &[CastingOption::Alternative {
            cost: ManaCost::NONE,
            parts: &[CostPart::Life(1)],
            condition: None,
        }],
        ..instant(mana("{B}"))
    }],
);

/// "{B}: You gain 1 life.", "{1}: You gain 1 life.", "{B}, Sacrifice a land: You gain 1 life." and, from
/// a hand, "{B}, Discard this card: You gain 1 life."
static BELL: CardDef = card(
    "Test Bell",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::DISCARD]))
            .in_zones(ZoneSet::HAND)
            .effect(&gain_life(you(), 1)),
    ])],
);
/// "{0}: You gain 1 life. Activate no more times each turn than the number of Swamps you control."
static CENSER: CardDef = card(
    "Test Censer",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&gain_life(you(), 1))
            .activate_no_more_times_than(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))))])],
);
/// Spoils of War's rule: "X is the number of creature cards in an opponent's graveyard as you cast this
/// spell. Distribute X +1/+1 counters among any number of target creatures."
static LOOT: CardDef = card(
    "Test Loot",
    &[Face {
        types: Types::SORCERY,
        cost: mana("{X}{B}"),
        has_mana_cost: true,
        abilities: &[
            Ability::rule_change(&RuleChange::spell_x_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::ChosenForCost,
                Filter::Types(Types::CREATURE),
            ))))
            .on_the_stack(),
            Ability::spell()
                .target(&TargetSpec::up_to_x(
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Divided {
                        spec: SpecIx::new(0),
                        total: DividedTotal::X,
                    },
                }),
        ],
        casting: &[CastingOption::Alternative {
            cost: ManaCost::NONE,
            parts: &[CostPart::Life(1)],
            condition: None,
        }],
        ..Face::EMPTY
    }],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[
    &DEARTH, &SWAMP, &PIT, &ALTAR, &TWO_BLACK, &HYBRID, &ONE_ANY, &OFFERING, &CLEARING, &DEFERRED,
    &BELL, &CENSER, &LOOT, &BEAR,
]);
const DECK: &Decklist = &[
    (4, "Test Dearth"),
    (12, "Test Swamp"),
    (10, "Test Pit"),
    (2, "Test Altar"),
    (4, "Test Two Black"),
    (4, "Test Hybrid"),
    (4, "Test One Any"),
    (4, "Test Offering"),
    (4, "Test Clearing"),
    (4, "Test Deferred"),
    (4, "Test Bell"),
    (4, "Test Censer"),
    (4, "Test Loot"),
    (10, "Test Bear"),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::only(me),
        ..Profile::EXACT
    });
    g
}

fn mine(g: &mut Game, name: &str, n: usize) -> Vec<Slot> {
    (0..n)
        .map(|_| g.give(g.me, name, Zone::Battlefield))
        .collect()
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    index_of(&g.current(), opt).is_some()
}

const fn activation(slot: Slot, ability: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    }
}

fn in_graveyard(g: &Game, slots: &[Slot]) -> usize {
    let there = |&&slot: &&Slot| g.s.object(slot).zone() == Zone::Graveyard;
    slots.iter().filter(there).count()
}

/// Casting it for its alternative cost.
const fn instead(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// {B}{B} takes two Swamps, which make the mana first. One Swamp and other black mana is not enough.
#[test]
fn a_spell_costs_a_swamp_for_each_black_symbol() {
    let mut g = game();
    g.give(g.them, "Test Dearth", Zone::Battlefield);
    let spell = g.give(g.me, "Test Two Black", Zone::Hand);
    let mut swamps = mine(&mut g, "Test Swamp", 1);
    mine(&mut g, "Test Pit", 1);
    assert!(!g.offers_cast(spell));
    swamps.extend(mine(&mut g, "Test Swamp", 1));
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(in_graveyard(&g, &swamps), 2);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// A hybrid symbol is black though blue mana pays it, and generic mana asks for nothing.
#[test]
fn a_hybrid_symbol_counts_and_generic_mana_does_not() {
    let mut g = game();
    mine(&mut g, "Test Dearth", 1);
    let hybrid = g.give(g.me, "Test Hybrid", Zone::Hand);
    let any = g.give(g.me, "Test One Any", Zone::Hand);
    mine(&mut g, "Test Pit", 1);
    assert!(!g.offers_cast(hybrid));
    assert!(g.offers_cast(any));
    let swamps = mine(&mut g, "Test Swamp", 1);
    g.pick(cast(hybrid));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(in_graveyard(&g, &swamps), 1);
}

/// The symbols are those of the mana cost, also where another cost is paid instead, and two of the
/// enchantment ask for two Swamps.
#[test]
fn an_unpaid_mana_cost_still_counts_for_each_enchantment() {
    let mut g = game();
    mine(&mut g, "Test Dearth", 2);
    let spell = g.give(g.me, "Test Deferred", Zone::Hand);
    let mut swamps = mine(&mut g, "Test Swamp", 1);
    assert!(!g.offers_cast(spell));
    swamps.extend(mine(&mut g, "Test Swamp", 1));
    g.pick(instead(spell));
    assert_eq!(in_graveyard(&g, &swamps), 2);
}

/// The Swamp sacrificed for the symbol is not the land that the spell's own cost takes.
#[test]
fn a_spells_own_sacrifice_needs_another_land() {
    let mut g = game();
    mine(&mut g, "Test Dearth", 1);
    let spell = g.give(g.me, "Test Offering", Zone::Hand);
    let mut lands = mine(&mut g, "Test Swamp", 1);
    assert!(!g.offers_cast(spell));
    lands.extend(mine(&mut g, "Test Pit", 1));
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(in_graveyard(&g, &lands), 2);
}

/// An X of the spell's own sacrifice leaves a Swamp for the symbol.
#[test]
fn a_spells_own_x_leaves_a_swamp_for_the_symbol() {
    let mut g = game();
    mine(&mut g, "Test Dearth", 1);
    let spell = g.give(g.me, "Test Clearing", Zone::Hand);
    mine(&mut g, "Test Swamp", 3);
    g.pick(cast(spell));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::X);
    assert_eq!(d.len(), 3, "0, 1 or 2 of the three lands: {d:?}");
}

/// The enchantment that is sacrificed for the mana still asks for its Swamp: the cost is locked in.
#[test]
fn the_number_of_swamps_is_locked_in_before_the_mana() {
    let mut g = game();
    let dearth = mine(&mut g, "Test Dearth", 1);
    mine(&mut g, "Test Altar", 1);
    let spell = g.give(g.me, "Test Hybrid", Zone::Hand);
    let swamps = mine(&mut g, "Test Swamp", 1);
    g.s.board().set_tapped(swamps[0], true);
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(in_graveyard(&g, &dearth), 1, "only it makes the mana");
    assert_eq!(in_graveyard(&g, &swamps), 1);
}

/// An activated ability costs a Swamp for its {B}, from a hand too, beside the land its own cost takes.
#[test]
fn an_ability_costs_a_swamp_for_each_black_symbol() {
    let mut g = game();
    mine(&mut g, "Test Dearth", 1);
    let bell = mine(&mut g, "Test Bell", 1)[0];
    let held = g.give(g.me, "Test Bell", Zone::Hand);
    let pits = mine(&mut g, "Test Pit", 2);
    assert!(offers(&mut g, activation(bell, 1)));
    for opt in [
        activation(bell, 0),
        activation(bell, 2),
        activation(held, 3),
    ] {
        assert!(!offers(&mut g, opt), "{opt:?}");
    }
    let swamp = mine(&mut g, "Test Swamp", 1);
    assert!(offers(&mut g, activation(bell, 2)));
    g.pick(activation(held, 3));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!((in_graveyard(&g, &swamp), in_graveyard(&g, &pits)), (1, 0));
    assert!(!offers(&mut g, activation(bell, 0)), "no Swamp is left");
}

/// The limit is the number at each activation: a Swamp that arrives allows one more, and one that
/// leaves undoes nothing.
#[test]
fn an_ability_is_limited_by_the_swamps_at_each_activation() {
    let mut g = game();
    let censer = mine(&mut g, "Test Censer", 1)[0];
    let ring = activation(censer, 0);
    g.give(g.them, "Test Swamp", Zone::Battlefield);
    assert!(!offers(&mut g, ring), "only the opponent has a Swamp");
    mine(&mut g, "Test Swamp", 2);
    for _ in 0..2 {
        g.pick(ring);
    }
    assert!(!offers(&mut g, ring), "both are on the stack");
    let another = mine(&mut g, "Test Censer", 1)[0];
    assert!(offers(&mut g, activation(another, 0)), "it counts its own");
    mine(&mut g, "Test Swamp", 1);
    g.pick(ring);
    assert!(!offers(&mut g, ring));
}

fn bury(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.give(g.them, "Test Bear", Zone::Graveyard);
    }
}

/// X is the two creature cards there and nothing else, and its mana is paid.
#[test]
fn a_defined_x_is_not_chosen_and_is_paid() {
    let mut g = game();
    let bear = mine(&mut g, "Test Bear", 1)[0];
    let spell = g.give(g.me, "Test Loot", Zone::Hand);
    bury(&mut g, 2);
    let mut lands = mine(&mut g, "Test Pit", 2);
    assert!(
        !offers(&mut g, cast(spell)),
        "X is 2, which takes {{2}}{{B}}"
    );
    lands.extend(mine(&mut g, "Test Pit", 2));
    g.pick(cast(spell));
    assert_ne!(g.current().kind, DecisionKind::X);
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        // One target rather than none.
        g.choose(crate::facade::Choice(u16::from(
            d.kind == DecisionKind::TargetCount,
        )));
    }
    assert_eq!(
        lands.iter().filter(|&&l| g.s.object(l).is_tapped()).count(),
        3
    );
    bury(&mut g, 1);
    g.pass_both();
    assert_eq!(g.s.counters_of(bear, CounterKind::PlusOne), 2);
}

/// With an empty graveyard X is 0, and the spell needs no target. For another cost X is the number too.
#[test]
fn a_defined_x_may_be_0_and_holds_for_another_cost() {
    let mut g = game();
    let first = g.give(g.me, "Test Loot", Zone::Hand);
    mine(&mut g, "Test Pit", 1);
    g.pick(cast(first));
    g.pass_both();
    let bear = mine(&mut g, "Test Bear", 1)[0];
    let second = g.give(g.me, "Test Loot", Zone::Hand);
    bury(&mut g, 3);
    g.pick(instead(second));
    assert_ne!(g.current().kind, DecisionKind::X);
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(crate::facade::Choice(u16::from(
            d.kind == DecisionKind::TargetCount,
        )));
    }
    g.pass_both();
    assert_eq!(g.s.counters_of(bear, CounterKind::PlusOne), 3);
}
