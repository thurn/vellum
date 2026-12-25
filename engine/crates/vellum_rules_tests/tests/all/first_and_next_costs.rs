//! Reductions that one thing of a turn uses up, with test-only cards: "The first activated ability
//! of an artifact you activate each turn costs {2} less to activate." and "The next spell you cast
//! this turn costs {1} less to cast."

use vellum_card::definition::card;
use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, AbilityCost, Amount, CardDef, Cost, CostPart, CostedAbilities, Effect, Face,
    KeywordEffect, ManaColor, ManaSet, ObjectAbility, Players, RuleChange, Types, mana,
};

use super::cast::{Game, ISLAND, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const PERMANENT: Face = Face {
    cost: mana("{9}"),
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};

static BOSS: CardDef = card(
    "Costs Boss",
    &[Face {
        abilities: &[Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilityCost::OF_ARTIFACTS,
                mana_abilities: true,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::FirstEachTurn,
                targeting: None,
            },
        ))],
        ..PERMANENT
    }],
);
/// An artifact with "{3}: You gain 1 life. {X}: You gain X life. {0}: You gain 1 life."
static ENGINE: CardDef = card(
    "Costs Engine",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::mana(mana("{3}"))).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::mana(mana("{X}"))).effect(&Effect::GainLife {
                player: you(),
                amount: Amount::X,
            }),
            Ability::activated(Cost::mana(mana("{0}"))).effect(&gain_life(you(), 1)),
        ],
        ..PERMANENT
    }],
);
/// An enchantment with "{3}: You gain 1 life."
static SHRINE: CardDef = card(
    "Costs Shrine",
    &[Face {
        abilities: &[Ability::activated(Cost::mana(mana("{3}"))).effect(&gain_life(you(), 1))],
        ..PERMANENT
    }],
);
/// An artifact with "{T}: Add {U}."
static MOX: CardDef = card(
    "Costs Mox",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::part(&CostPart::TAP),
            ManaSet::one(ManaColor::Blue),
        )],
        ..PERMANENT
    }],
);
/// "The next spell you cast this turn costs {1} less to cast." for {0}.
static DISCOUNT: CardDef = card(
    "Costs Discount",
    &[Face {
        cost: mana("{0}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&Effect::Keyword(
            &KeywordEffect::NextSpellCostsLess(Players::You, 1),
        ))],
        ..PERMANENT
    }],
);
/// "You gain 1 life." for {2}, an instant.
static BALM: CardDef = card(
    "Costs Balm",
    &[Face {
        cost: mana("{2}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..PERMANENT
    }],
);

static CARDS: CardTable =
    CardTable::new(&[&ISLAND, &BOSS, &ENGINE, &SHRINE, &MOX, &DISCOUNT, &BALM]);
const DECK: &Decklist = &[
    (20, ISLAND.name),
    (4, BOSS.name),
    (4, ENGINE.name),
    (4, SHRINE.name),
    (4, MOX.name),
    (4, DISCOUNT.name),
    (4, BALM.name),
];

fn game(islands: usize, permanents: &[&CardDef]) -> (Game, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..islands {
        g.give(g.me, ISLAND.name, Zone::Battlefield);
    }
    let slots = permanents
        .iter()
        .map(|def| g.give(g.me, def.name, Zone::Battlefield))
        .collect();
    (g, slots)
}

fn ability(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    }
}

fn offers(g: &mut Game, option: Opt) -> bool {
    index_of(&g.current(), option).is_some()
}

/// Takes `option`, pays for it and lets everything on the stack resolve.
fn take(g: &mut Game, option: Opt) {
    g.pick(option);
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

/// Casting one of `cards`, which are alike: the game offers one of them for all.
fn cast_one_of(g: &mut Game, cards: &[Slot]) -> Opt {
    let offered = (cards.iter()).find(|&&card| g.offers_cast(card));
    super::cast::cast(*offered.expect("one of the cards is offered"))
}

/// How many of the player's permanents are tapped.
fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

#[test]
fn only_the_first_ability_of_an_artifact_costs_less() {
    let (mut g, slots) = game(3, &[&BOSS, &ENGINE, &SHRINE]);
    take(&mut g, ability(slots[1], 0));
    assert_eq!(tapped(&g), 1);
    // Two Islands are left, and {3} costs {3} again.
    assert!(!offers(&mut g, ability(slots[1], 0)));

    // An ability of another permanent costs what it says and is not the first.
    let (mut g, slots) = game(4, &[&BOSS, &ENGINE, &SHRINE]);
    take(&mut g, ability(slots[2], 0));
    assert_eq!(tapped(&g), 3);
    take(&mut g, ability(slots[1], 0));
    assert_eq!(tapped(&g), 4);
}

/// "Even if the first ability you activated didn't cost any mana to begin with."
#[test]
fn a_free_ability_is_the_first() {
    let (mut g, slots) = game(2, &[&BOSS, &ENGINE]);
    assert!(offers(&mut g, ability(slots[1], 0)));
    take(&mut g, ability(slots[1], 2));
    assert!(!offers(&mut g, ability(slots[1], 0)));
}

/// The reduction is found again once X is announced (see CR 601.2b), though the activation has
/// begun and is itself the first of the turn by then.
#[test]
fn the_first_ability_keeps_its_reduction_through_x() {
    let (mut g, slots) = game(2, &[&BOSS, &ENGINE]);
    g.pick(ability(slots[1], 1));
    g.pick(Opt::Number(4));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
    assert_eq!(tapped(&g), 2);
    assert_eq!(life(&g), 24);
}

/// An ability begun before the mana abilities that pay for it is the first, and a mana ability of
/// an artifact that paid for a spell is the first of the later ones.
#[test]
fn a_mana_ability_of_an_artifact_counts() {
    let (mut g, slots) = game(0, &[&BOSS, &ENGINE, &MOX]);
    take(&mut g, ability(slots[1], 0));
    assert_eq!(tapped(&g), 1);

    let (mut g, slots) = game(0, &[&BOSS, &ENGINE, &MOX, &MOX]);
    let balm = g.give(g.me, BALM.name, Zone::Hand);
    assert!(offers(&mut g, ability(slots[1], 0)));
    take(&mut g, super::cast::cast(balm));
    assert_eq!(tapped(&g), 2);
    // One Island would pay for {3} less {2}, and three pay for {3}.
    g.give(g.me, ISLAND.name, Zone::Battlefield);
    assert!(!offers(&mut g, ability(slots[1], 0)));
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

#[test]
fn the_next_spell_costs_less_and_the_one_after_it_does_not() {
    let (mut g, _) = game(2, &[]);
    let me = g.me;
    let discount = g.give(me, DISCOUNT.name, Zone::Hand);
    let balms = [0; 2].map(|_| g.give(me, BALM.name, Zone::Hand));
    take(&mut g, super::cast::cast(discount));
    let spell = cast_one_of(&mut g, &balms);
    take(&mut g, spell);
    assert_eq!(tapped(&g), 1);
    assert!(balms.iter().all(|&balm| !g.offers_cast(balm)));
}

/// Two discounts that wait together both lower the same spell. One that is itself cast under
/// another uses that other up, though it has no generic mana to lower.
#[test]
fn discounts_add_up_and_a_free_spell_uses_one_up() {
    let (mut g, _) = game(1, &[]);
    let me = g.me;
    let discounts = [0; 2].map(|_| g.give(me, DISCOUNT.name, Zone::Hand));
    let balms = [0; 2].map(|_| g.give(me, BALM.name, Zone::Hand));
    // Both are on the stack before either resolves.
    for _ in discounts {
        let spell = cast_one_of(&mut g, &discounts);
        g.pick(spell);
        while g.current().kind != DecisionKind::Priority {
            g.choose(Choice(0));
        }
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    let spell = cast_one_of(&mut g, &balms);
    take(&mut g, spell);
    assert_eq!(tapped(&g), 0);
    assert!(balms.iter().all(|&balm| !g.offers_cast(balm)));

    let (mut g, _) = game(0, &[]);
    let me = g.me;
    let discounts = [0; 2].map(|_| g.give(me, DISCOUNT.name, Zone::Hand));
    let balm = g.give(me, BALM.name, Zone::Hand);
    for _ in discounts {
        let spell = cast_one_of(&mut g, &discounts);
        take(&mut g, spell);
    }
    assert!(!g.offers_cast(balm), "one {{1}} is left to pay");
}
