//! Freerunning whose cost is an action, and what asks whether a card or a spell has freerunning,
//! each on a test-only card. The keyword's condition is tested with the other keyword costs.

use vellum_card::effect::build::{gain_life, return_to_hand, sequence, target};
use vellum_card::{
    AlsoPays, Colors, CostPart, LayerSpec, ManaColor, ManaRestriction, ManaSet, Modification,
    Objects, Players, RuleChange, Subtype, Subtypes, Words, ZoneSet,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, CostKeyword, Face, FaceIx, ManaCost, TargetSpec,
    Types,
};
use crate::facade::combat::damage;
use crate::facade::filter::{Evaluate, Filter};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

/// A {4} sorcery, "Freerunning—Return a blue creature you control to its owner's hand. Return
/// target creature to its owner's hand. You gain 1 life."
static ESCAPE: CardDef = vellum_card::card(
    "Test Freerunning Action",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::SORCERY)
        .casting(&[CastingOption::keyed_parts(
            CostKeyword::Freerunning,
            &[CostPart::return_to_hand(Filter::All(&[
                Filter::Colors(Colors::BLUE),
                CREATURE,
                Filter::Whose(&Players::You),
            ]))],
        )])
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::permanent(CREATURE)])
            .effect(&sequence(&[
                return_to_hand(target()),
                gain_life(Players::You, 1),
            ]))])],
);
/// "Assassin spells you cast have freerunning {1}."
static GIVER: CardDef = vellum_card::card(
    "Test Assassin Freerunning Giver",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have(
            Players::You,
            Filter::Subtype(Subtype::Assassin),
            CostKeyword::Freerunning,
            ManaCost::generic(1),
        ))])],
);
const TWO_TWO: Face = Face::EMPTY
    .cost(ManaCost::generic(2))
    .types(Types::CREATURE)
    .power_toughness(2, 2);
static ASSASSIN: CardDef = vellum_card::card(
    "Test Freerunning Assassin",
    &[TWO_TWO.subtypes(Subtypes::of(&[Subtype::Assassin]))],
);
/// "Creature spells you control and creature cards you own are Assassins in addition to their
/// other types."
static MAKER: CardDef = vellum_card::card(
    "Test Everywhere Assassins",
    &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[CREATURE, Filter::Whose(&Players::You)])),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Assassin)],
        })])],
);
static BLUE_BEAR: CardDef = vellum_card::card("Test Blue Bear", &[TWO_TWO.colors(Colors::BLUE)]);
static BEAR: CardDef = vellum_card::card("Test Colorless Bear", &[TWO_TWO]);
/// "{T}: Add one mana of any color. Spend this mana only to cast a spell that has freerunning."
static HEADQUARTERS: CardDef = vellum_card::card(
    "Test Headquarters",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(
                &ManaRestriction {
                    cast: Filter::HasFreerunning,
                    from: ZoneSet::ALL,
                    also: AlsoPays::Nothing,
                    rider: None,
                },
            ),
        ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ESCAPE,
    &GIVER,
    &ASSASSIN,
    &MAKER,
    &BLUE_BEAR,
    &BEAR,
    &HEADQUARTERS,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, ESCAPE.name),
    (2, GIVER.name),
    (3, ASSASSIN.name),
    (2, MAKER.name),
    (3, BLUE_BEAR.name),
    (3, BEAR.name),
    (5, HEADQUARTERS.name),
];
/// The deck without the card that gives freerunning.
const PRINTED_DECK: &Decklist = &[
    (25, LAND.name),
    (2, ESCAPE.name),
    (3, ASSASSIN.name),
    (2, BEAR.name),
    (8, HEADQUARTERS.name),
];

const PRINTED: Castings = Castings::only(0);
const GRANTED: Castings = Castings::NONE.with_keyed(0);

fn with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

fn offered(g: &mut Game, slot: Slot, costs: Castings) -> bool {
    index_of(&g.current(), with(slot, costs)).is_some()
}

fn has_freerunning(g: &Game, slot: Slot) -> bool {
    Filter::HasFreerunning.matches(&g.s, &g.t, slot, g.me, &Words::NONE)
}

/// A game where an Assassin of P0's has dealt P1 combat damage this turn.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let assassin = g.give(g.me, ASSASSIN.name, Zone::Battlefield);
    g.current();
    let source = g.s.object_ref(assassin);
    let them = Recipient::Player(g.them);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    assert!(damage::deal(&mut game, source, them, 2, true).unwrap() > 0);
    g
}

/// Takes `wanted` wherever it is offered, and else the first answer, until its caster has
/// priority again.
fn finish(g: &mut Game, wanted: &[Slot]) {
    let mut wanted = wanted.iter();
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        let next = wanted.clone().next();
        if let Some(&slot) = next
            && object_index(&d, slot).is_some()
        {
            wanted.next();
            g.pick_object(slot);
        } else {
            g.choose(Choice(0));
        }
    }
}

#[test]
fn a_cost_that_is_an_action_is_offered_only_with_a_creature_to_return() {
    let mut g = game();
    let spell = g.give(g.me, ESCAPE.name, Zone::Hand);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.them, BLUE_BEAR.name, Zone::Battlefield);
    assert!(!offered(&mut g, spell, PRINTED), "no blue creature of P0's");
    let blue = g.give(g.me, BLUE_BEAR.name, Zone::Battlefield);
    assert!(offered(&mut g, spell, PRINTED));
    assert!(!offered(&mut g, spell, Castings::NONE), "P0 has no mana");
    let target = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.pick(with(spell, PRINTED));
    finish(&mut g, &[target, blue]);
    assert_eq!(g.s.object(blue).zone(), Zone::Hand, "paid with it");
    g.pass_both();
    assert_eq!(g.s.object(target).zone(), Zone::Hand);
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// The target is chosen before costs are paid (see CR 601.2c and CR 601.2h), so the creature
/// returned may be the target, and the spell then has no legal target (see CR 608.2b).
#[test]
fn a_creature_returned_as_the_cost_may_be_the_spells_target() {
    let mut g = game();
    let spell = g.give(g.me, ESCAPE.name, Zone::Hand);
    let blue = g.give(g.me, BLUE_BEAR.name, Zone::Battlefield);
    g.pick(with(spell, PRINTED));
    finish(&mut g, &[blue, blue]);
    assert_eq!(g.s.object(blue).zone(), Zone::Hand);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).life(), 20, "none of it happens");
}

#[test]
fn a_card_in_a_graveyard_has_freerunning_only_when_it_prints_it() {
    let mut g = game();
    let printed = g.give(g.me, ESCAPE.name, Zone::Graveyard);
    let assassin = g.give(g.me, ASSASSIN.name, Zone::Graveyard);
    g.give(g.me, GIVER.name, Zone::Battlefield);
    g.current();
    assert!(has_freerunning(&g, printed));
    assert!(!has_freerunning(&g, assassin), "it is no spell");
}

#[test]
fn a_spell_has_the_freerunning_a_rule_gives_it_even_cast_for_its_mana_cost() {
    let mut g = game();
    for _ in 0..4 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let assassin = g.give(g.me, ASSASSIN.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Hand);
    g.current();
    assert!(!has_freerunning(&g, assassin), "not while in the hand");
    g.pick(cast(assassin));
    finish(&mut g, &[]);
    assert!(has_freerunning(&g, assassin));
    g.pass_both();
    g.pick(cast(bear));
    finish(&mut g, &[]);
    assert!(!has_freerunning(&g, bear));
}

/// A creature spell is given what Assassin spells have while an effect makes it one, off the
/// battlefield too.
#[test]
fn a_spell_that_an_effect_makes_an_assassin_is_given_what_assassin_spells_have() {
    let mut g = game();
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Hand);
    assert!(!offered(&mut g, bear, GRANTED));
    g.give(g.me, MAKER.name, Zone::Battlefield);
    assert!(offered(&mut g, bear, GRANTED));
}

/// Two lands whose mana is only for spells that have freerunning, for spells of {2} cast for
/// their mana costs: an Assassin has it only while a rule gives it.
#[test]
fn mana_for_spells_that_have_freerunning_pays_their_mana_costs() {
    for (deck, given) in [(DECK, true), (PRINTED_DECK, false)] {
        let mut g = Game::with(&CARDS, deck, Profile::EXACT);
        let lands: Vec<Slot> = (0..4)
            .map(|_| g.give(g.me, HEADQUARTERS.name, Zone::Battlefield))
            .collect();
        if given {
            g.give(g.me, GIVER.name, Zone::Battlefield);
        }
        let assassin = g.give(g.me, ASSASSIN.name, Zone::Hand);
        let bear = g.give(g.me, BEAR.name, Zone::Hand);
        let printed = g.give(g.me, ESCAPE.name, Zone::Hand);
        g.give(g.them, BEAR.name, Zone::Battlefield);
        assert_eq!(offered(&mut g, assassin, Castings::NONE), given);
        assert!(!offered(&mut g, bear, Castings::NONE));
        assert!(offered(&mut g, printed, Castings::NONE), "given: {given}");
        g.pick(cast(printed));
        finish(&mut g, &[]);
        assert_eq!(g.s.object(printed).zone(), Zone::Stack);
        assert!(lands.iter().all(|&land| g.s.object(land).is_tapped()));
    }
}
