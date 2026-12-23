//! Paying monocolored hybrid symbols, such as {2/W} (see CR 107.4e): which lands pay, what a
//! minimum adds, and payments by hand, by convoke and for an activated ability.

use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, Colors, Cost, Face, Keywords, ManaColor, ManaSet, Players, Purpose, RuleChange, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Payment, Profile};
use vellum_card::effect::build::{draw, you};
use vellum_card::{CardDef, ManaCost, SpellCost, card, mana};

static NOTHING: Ability = Ability::spell();

const fn sorcery(cost: ManaCost, keywords: Keywords) -> Face {
    Face {
        cost,
        has_mana_cost: true,
        types: Types::SORCERY,
        keywords,
        abilities: std::slice::from_ref(&NOTHING),
        ..Face::EMPTY
    }
}

static WHITE_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::White));
static BLUE_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Blue));
static RED_MANA: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::Red));
static TWO_COLORLESS: Ability = Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2));

const fn land(ability: &'static Ability) -> Face {
    Face::EMPTY
        .types(Types::LAND)
        .abilities(std::slice::from_ref(ability))
}

const fn body(colors: Colors) -> Face {
    Face {
        colors,
        has_mana_cost: true,
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
}

const fn costs(change: SpellCost) -> RuleChange {
    RuleChange::spell_costs(Players::EachPlayer, Filter::Any, change)
}

/// Spectral Procession's cost.
static WHITE: CardDef = card(
    "Test Three White",
    &[sorcery(mana("{2/W}{2/W}{2/W}"), Keywords::NONE)],
);
static TWO: CardDef = card(
    "Test Two Colors",
    &[sorcery(mana("{2/W}{2/U}"), Keywords::NONE)],
);
static CONVOKED: CardDef = card(
    "Test Convoked",
    &[sorcery(mana("{2/W}{2/U}"), Keywords::CONVOKE)],
);
static PLAINS: CardDef = card("Test Plains", &[land(&WHITE_MANA)]);
static ISLAND: CardDef = card("Test Island", &[land(&BLUE_MANA)]);
static MOUNTAIN: CardDef = card("Test Mountain", &[land(&RED_MANA)]);
static TOMB: CardDef = card("Test Two Colorless", &[land(&TWO_COLORLESS)]);
static WHITE_CREATURE: CardDef = card("Test White Creature", &[body(Colors::WHITE)]);
static COLORLESS: CardDef = card("Test Colorless Creature", &[body(Colors::NONE)]);
/// Trinisphere's minimum.
static MINIMUM: CardDef = card(
    "Test Minimum",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&costs(SpellCost::AtLeast(3)))])],
);
static ARTIFACT: CardDef = card(
    "Test Activated Hybrid",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::mana(mana("{2/W}{2/U}"))).effect(&draw(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &WHITE,
    &TWO,
    &CONVOKED,
    &PLAINS,
    &ISLAND,
    &MOUNTAIN,
    &TOMB,
    &WHITE_CREATURE,
    &COLORLESS,
    &MINIMUM,
    &ARTIFACT,
]);
const DECK: &Decklist = &[
    (4, WHITE.name),
    (4, TWO.name),
    (4, CONVOKED.name),
    (6, PLAINS.name),
    (6, ISLAND.name),
    (6, MOUNTAIN.name),
    (4, TOMB.name),
    (2, WHITE_CREATURE.name),
    (2, COLORLESS.name),
    (1, MINIMUM.name),
    (1, ARTIFACT.name),
];

fn game(payment: Payment) -> Game {
    Game::with(
        &CARDS,
        DECK,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

fn hand(g: &mut Game, card: &CardDef) -> Slot {
    g.give(g.me, card.name, Zone::Hand)
}

fn permanents(g: &mut Game, cards: &[&CardDef]) -> Vec<Slot> {
    cards
        .iter()
        .map(|card| g.give(g.me, card.name, Zone::Battlefield))
        .collect()
}

fn tapped(g: &Game, slots: &[Slot]) -> Vec<bool> {
    slots
        .iter()
        .map(|&slot| g.s.object(slot).is_tapped())
        .collect()
}

fn options(d: &Decision) -> impl Iterator<Item = Opt> + '_ {
    (0..d.len()).filter_map(|i| d.candidates.option(Choice(i as u16)))
}

const PAYMENTS: [Payment; 2] = [Payment::KeepMostPayable, Payment::Greedy];

#[test]
fn the_payment_taps_the_fewest_lands() {
    for payment in PAYMENTS {
        let mut g = game(payment);
        let spell = hand(&mut g, &TWO);
        let lands = permanents(&mut g, &[&PLAINS, &ISLAND, &MOUNTAIN, &MOUNTAIN]);
        g.pick(cast(spell));
        assert_eq!(g.s.object(spell).zone(), Zone::Stack);
        assert_eq!(tapped(&g, &lands), [true, true, false, false]);
    }
}

/// A land of {C}{C} and one that makes white or blue leave the other color for another spell,
/// which {W}{U} would not.
#[test]
fn the_payment_leaves_the_most_colors_untapped() {
    for payment in PAYMENTS {
        let mut g = game(payment);
        let spell = hand(&mut g, &TWO);
        let lands = permanents(&mut g, &[&PLAINS, &ISLAND, &TOMB]);
        g.pick(cast(spell));
        let [plains, island, tomb] = tapped(&g, &lands)[..] else {
            panic!("three lands");
        };
        assert!(tomb && plains != island);
    }
}

#[test]
fn a_minimum_of_three_mana_costs_one_more_than_two_colored_halves() {
    for (lands, payable) in [
        (&[&PLAINS, &ISLAND][..], false),
        (&[&PLAINS, &ISLAND, &MOUNTAIN][..], true),
        // {W}{2} already costs three.
        (&[&PLAINS, &MOUNTAIN, &MOUNTAIN][..], true),
        (&[&MOUNTAIN, &MOUNTAIN, &MOUNTAIN][..], false),
    ] {
        let mut g = game(Payment::KeepMostPayable);
        let spell = hand(&mut g, &TWO);
        permanents(&mut g, &[&MINIMUM]);
        let lands = permanents(&mut g, lands);
        assert_eq!(g.offers_cast(spell), payable, "{} lands", lands.len());
        if payable {
            g.pick(cast(spell));
            assert_eq!(tapped(&g, &lands), [true; 3]);
        }
    }
}

/// Mana tapped by hand chooses the halves: red mana pays half of a {2}, white mana a {2/W}.
#[test]
fn mana_tapped_by_hand_pays_the_half_it_can() {
    let mut g = game(Payment::Manual);
    let spell = hand(&mut g, &TWO);
    let lands = permanents(&mut g, &[&PLAINS, &MOUNTAIN, &MOUNTAIN]);
    g.pick(cast(spell));
    // The second Mountain is then the only land left, and pays without a question.
    for color in [ManaColor::Red, ManaColor::White] {
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::ManaPayment);
        let tap = options(&d)
            .find(|opt| matches!(opt, Opt::Mana { color: made, .. } if *made == color))
            .expect("a land of the color");
        g.pick(tap);
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(tapped(&g, &lands), [true; 3]);
}

/// Convoke (see CR 702.51a): a white creature pays {2/W} whole, and a colorless creature one
/// mana of the {2} that {2/U} is paid as.
#[test]
fn creatures_convoke_either_half() {
    let mut g = game(Payment::KeepMostPayable);
    let spell = hand(&mut g, &CONVOKED);
    let creatures = permanents(&mut g, &[&WHITE_CREATURE, &COLORLESS]);
    let lands = permanents(&mut g, &[&MOUNTAIN]);
    assert!(g.offers_cast(spell));
    g.pick(cast(spell));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Convoke, "{d:?}");
    // The one Mountain can't pay {2/U}, so the colorless creature then has to help.
    g.pick(Opt::Object(creatures[0]));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(tapped(&g, &creatures), [true; 2]);
    assert_eq!(tapped(&g, &lands), [true]);

    let mut g = game(Payment::KeepMostPayable);
    let spell = hand(&mut g, &CONVOKED);
    permanents(&mut g, &[&WHITE_CREATURE, &COLORLESS]);
    assert!(!g.offers_cast(spell), "one mana of {{2/U}} is left to pay");
}

#[test]
fn an_activated_ability_pays_the_same_way() {
    for (lands, payable) in [
        (&[&PLAINS, &ISLAND][..], true),
        (&[&MOUNTAIN; 4][..], true),
        (&[&MOUNTAIN; 3][..], false),
    ] {
        let mut g = game(Payment::KeepMostPayable);
        let artifact = permanents(&mut g, &[&ARTIFACT])[0];
        let lands = permanents(&mut g, lands);
        let d = g.current();
        let activate =
            options(&d).find(|opt| matches!(opt, Opt::Activate { slot, .. } if *slot == artifact));
        assert_eq!(activate.is_some(), payable);
        if let Some(activate) = activate {
            g.pick(activate);
            assert_eq!(tapped(&g, &lands), vec![true; lands.len()]);
        }
    }
}
