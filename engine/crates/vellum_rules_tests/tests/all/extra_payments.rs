//! How much a player may pay for an additional cost that a rule lets them pay any number of times,
//! more mana for counters or a granted replicate, where something else changes what the spell costs,
//! and what becomes of the payment when the spell is copied or its source is gone.

use vellum_card::definition::card;
use vellum_card::effect::build::{
    copy_spell_except_keeping_targets, deal_damage_to_any_target, draw, target, you,
};
use vellum_card::prelude::creature;
use vellum_card::{
    Ability, CardDef, Colors, CopyException, CostPart, CounterKind, ExceptIx, Face, Filter, Modal,
    Mode, Objects, Players, Purpose, Recipients, RuleChange, SpellCost, TargetKind, TargetSpec,
    Types, mana,
};

use super::cast::Game;
use super::cost_clauses::{
    CHEAP_CREATURE, CHORUS_RULE, DJINN_RULE, MOUNTAIN, RED_BOLT, cast_spell,
};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// "Creature spells you cast cost {2} less to cast. Instant spells that target a permanent cost
/// {1} more to cast."
static PRICE_RULES: CardDef = card(
    "Test Price Rules",
    &[Face {
        types: Types::ARTIFACT,
        cost: mana("{2}"),
        has_mana_cost: true,
        abilities: &[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                creature(),
                SpellCost::Less(2),
            )),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::EachPlayer,
                Filter::Targets {
                    what: &Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Any,
                    }),
                    only: false,
                },
                SpellCost::More(1),
            )),
        ],
        ..Face::EMPTY
    }],
);

static PHYREXIAN_CREATURE: CardDef = card(
    "Test Phyrexian Creature",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        colors: Colors::BLUE,
        cost: mana("{1}{U/P}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Spells that target a player cost an additional 3 life to cast."
static LIFE_TAX: CardDef = card(
    "Test Life Tax",
    &[Face {
        types: Types::ENCHANTMENT,
        cost: mana("{2}"),
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::Targets {
                what: &Recipients::Players(Players::EachPlayer),
                only: false,
            },
            SpellCost::Life(3),
        ))],
        ..Face::EMPTY
    }],
);

static PHYREXIAN_BOLT: CardDef = card(
    "Test Phyrexian Bolt",
    &[Face {
        types: Types::INSTANT,
        colors: Colors::RED,
        cost: mana("{R/P}"),
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1))],
        ..Face::EMPTY
    }],
);

static HYBRID_PHYREXIAN_DRAW: CardDef = card(
    "Test Hybrid Phyrexian Draw",
    &[Face {
        types: Types::INSTANT,
        cost: mana("{1}{R/G/P}"),
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&draw(you(), 1))],
        ..Face::EMPTY
    }],
);

static SACRIFICE_BOLT: CardDef = card(
    "Test Sacrifice Bolt",
    &[Face {
        types: Types::INSTANT,
        colors: Colors::RED,
        cost: mana("{R}"),
        has_mana_cost: true,
        additional_cost: &[CostPart::sacrifice(creature())],
        abilities: &[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3))],
        ..Face::EMPTY
    }],
);

static SPREE: CardDef = card(
    "Test Spree",
    &[Face {
        types: Types::INSTANT,
        colors: Colors::RED,
        cost: mana("{R}"),
        has_mana_cost: true,
        abilities: &[Ability::modal(&Modal::spree(&[
            Mode::new(&draw(you(), 1), &[]).costed(mana("{1}"), None),
            Mode::new(&draw(you(), 2), &[]).costed(mana("{2}"), None),
        ]))],
        ..Face::EMPTY
    }],
);

static COPY_CREATURE_SPELL: CardDef = card(
    "Test Copy Creature Spell",
    &[Face {
        types: Types::INSTANT,
        cost: mana("{1}"),
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, creature()))
            .effect(&copy_spell_except_keeping_targets(
                target(),
                ExceptIx::new(0),
            ))],
        excepts: &[CopyException::NOT_LEGENDARY],
        ..Face::EMPTY
    }],
);

/// Cards whose costs change what an additional payment may be, apart from the table of
/// [`super::cost_clauses`], since a rule that prices targets changes how every cast in the game is checked.
static CARDS: CardTable = CardTable::new(&[
    &MOUNTAIN,
    &CHEAP_CREATURE,
    &RED_BOLT,
    &CHORUS_RULE,
    &DJINN_RULE,
    &PRICE_RULES,
    &PHYREXIAN_CREATURE,
    &LIFE_TAX,
    &PHYREXIAN_BOLT,
    &HYBRID_PHYREXIAN_DRAW,
    &SACRIFICE_BOLT,
    &SPREE,
    &COPY_CREATURE_SPELL,
]);

const DECK: &Decklist = &[
    (24, MOUNTAIN.name),
    (4, CHEAP_CREATURE.name),
    (4, RED_BOLT.name),
    (4, CHORUS_RULE.name),
    (4, DJINN_RULE.name),
    (4, PRICE_RULES.name),
    (4, PHYREXIAN_CREATURE.name),
    (4, LIFE_TAX.name),
    (4, PHYREXIAN_BOLT.name),
    (4, HYBRID_PHYREXIAN_DRAW.name),
    (4, SACRIFICE_BOLT.name),
    (4, SPREE.name),
    (4, COPY_CREATURE_SPELL.name),
];

/// The greatest number that the question asked now offers.
fn greatest_offered(game: &mut Game) -> u64 {
    let asked = game.current();
    let numbers = asked.candidates.options().filter_map(|o| match o {
        Opt::Number(n) => Some(u64::from(n)),
        _ => None,
    });
    numbers.max().expect("a question about a number")
}

/// A reduction takes its mana off the payment for counters too: {1}, 4 more and 2 less is 3.
#[test]
fn paying_more_for_counters_counts_what_a_reduction_leaves() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.give(game.me, CHORUS_RULE.name, Zone::Battlefield);
    game.give(game.me, PRICE_RULES.name, Zone::Battlefield);
    for _ in 0..3 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let creature = game.give(game.me, CHEAP_CREATURE.name, Zone::Hand);
    cast_spell(&mut game, creature);
    assert_eq!(game.current().prompt.purpose, Purpose::PayMoreForCounters);
    assert_eq!(greatest_offered(&mut game), 4);
    game.pick(Opt::Number(4));
    game.pass_both();
    assert_eq!(game.s.counters(creature).get(CounterKind::PlusOne), 4);
}

/// Only life can pay for {U/P} here, so that is not asked, and the counters are asked about next.
#[test]
fn paying_more_for_counters_follows_a_settled_phyrexian_payment() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.give(game.me, CHORUS_RULE.name, Zone::Battlefield);
    for _ in 0..3 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let creature = game.give(game.me, PHYREXIAN_CREATURE.name, Zone::Hand);
    cast_spell(&mut game, creature);
    assert_eq!(game.current().prompt.purpose, Purpose::PayMoreForCounters);
    assert_eq!(greatest_offered(&mut game), 2);
    game.pick(Opt::Number(2));
    game.pass_both();
    assert_eq!(game.s.counters(creature).get(CounterKind::PlusOne), 2);
    assert_eq!(game.s.player(game.me).life(), 18);
}

/// Where a rule prices targets, the replicate payments offered still end at what can be paid.
#[test]
fn granted_replicate_is_limited_by_mana_where_targets_have_prices() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.give(game.me, DJINN_RULE.name, Zone::Battlefield);
    game.give(game.me, PRICE_RULES.name, Zone::Battlefield);
    for _ in 0..3 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let bolt = game.give(game.me, RED_BOLT.name, Zone::Hand);
    cast_spell(&mut game, bolt);
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    assert_eq!(greatest_offered(&mut game), 2);
}

/// A spell whose replicate came from a creature sacrificed for it has no replicate as it becomes
/// cast (see CR 601.2i), so nothing copies it.
#[test]
fn granted_replicate_is_lost_when_its_source_is_sacrificed_for_the_spell() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let djinn = game.give(game.me, DJINN_RULE.name, Zone::Battlefield);
    game.give(game.me, CHEAP_CREATURE.name, Zone::Battlefield);
    for _ in 0..2 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let bolt = game.give(game.me, SACRIFICE_BOLT.name, Zone::Hand);
    cast_spell(&mut game, bolt);
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    game.pick(Opt::Number(1));
    game.pick(Opt::Player(game.them));
    game.pick_object(djinn);
    assert_eq!(game.s.object(djinn).zone(), Zone::Graveyard);
    assert_eq!(game.s.stack().len(), 1);
}

/// The replicate payments leave mana for one mode, and the modes offered are those that the mana
/// left after them can pay for: the spell and its copy each draw one card, not two.
#[test]
fn granted_replicate_leaves_mana_for_a_spree_mode() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.give(game.me, DJINN_RULE.name, Zone::Battlefield);
    for _ in 0..3 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let spree = game.give(game.me, SPREE.name, Zone::Hand);
    cast_spell(&mut game, spree);
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    assert_eq!(greatest_offered(&mut game), 1);
    game.pick(Opt::Number(1));
    // Only the mode that costs {1} can be paid for, so it is chosen without asking.
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(game.s.stack().len(), 2);
    let hand = game.s.zone(ZoneKey::Of(game.me, Zone::Hand)).count();
    game.pass_both();
    game.pass_both();
    game.pass_both();
    let drawn = game.s.zone(ZoneKey::Of(game.me, Zone::Hand)).count() - hand;
    assert_eq!(drawn, 2);
}

/// A game whose starting player has `life` life, `mountains` red sources and a rule that gives
/// their instants replicate, as they cast `spell`.
fn casting_with_replicate(life: i16, mountains: usize, spell: &CardDef) -> Game {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.s.board().set_life(game.me, life);
    game.give(game.me, DJINN_RULE.name, Zone::Battlefield);
    for _ in 0..mountains {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let spell = game.give(game.me, spell.name, Zone::Hand);
    cast_spell(&mut game, spell);
    game
}

/// The answers of the question asked now, which is how many Phyrexian symbols to pay with life.
fn life_offered(game: &mut Game) -> Vec<Opt> {
    let asked = game.current();
    assert_eq!(asked.prompt.purpose, Purpose::PhyrexianCost);
    asked.candidates.options().collect()
}

/// With no red mana, 2 life pays for {R/P} and for each replicate payment of it (see CR 107.4f):
/// 20 life pays for the spell and 9 more. Only life can pay, so it is not asked about.
#[test]
fn life_alone_pays_a_granted_replicate_of_a_phyrexian_cost() {
    let mut game = casting_with_replicate(20, 0, &PHYREXIAN_BOLT);
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    assert_eq!(greatest_offered(&mut game), 9);
    game.pick(Opt::Number(3));
    game.pick(Opt::Player(game.them));
    assert_eq!(game.s.player(game.me).life(), 12);
    assert_eq!(game.s.stack().len(), 2);
}

/// Life pays for some of the added symbols and mana for the rest: with two red sources and three
/// payments, at least one symbol is paid with life.
#[test]
fn life_and_mana_share_a_granted_replicate() {
    let mut game = casting_with_replicate(20, 2, &PHYREXIAN_BOLT);
    assert_eq!(life_offered(&mut game), [0, 1].map(Opt::Number));
    game.pick(Opt::Number(1));
    // Two payments with mana, and nine with the 18 life that the spell's own symbol leaves.
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    assert_eq!(greatest_offered(&mut game), 11);
    game.pick(Opt::Number(3));
    assert_eq!(life_offered(&mut game), [1, 2, 3].map(Opt::Number));
    let prompt = game.current().prompt;
    assert_eq!(prompt.cost, mana("{R/P}{R/P}{R/P}"));
    assert_eq!((prompt.most, prompt.count), (3, 0));
    game.pick(Opt::Number(2));
    game.pick(Opt::Player(game.them));
    assert_eq!(game.s.player(game.me).life(), 14);
    let battlefield = game.s.zone(ZoneKey::Of(game.me, Zone::Battlefield));
    let left = (battlefield.sorted(|slot| slot).into_iter())
        .filter(|&slot| game.s.definition_name(&game.t, slot) == MOUNTAIN.name)
        .filter(|&slot| !game.s.object(slot).is_tapped())
        .count();
    assert_eq!(left, 1);
}

/// A player pays only life they have (see CR 119.4), and the spell's own symbol takes 2 of it.
#[test]
fn too_little_life_limits_a_granted_replicate() {
    let mut game = casting_with_replicate(5, 0, &PHYREXIAN_BOLT);
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    assert_eq!(greatest_offered(&mut game), 1);

    let mut game = casting_with_replicate(3, 0, &PHYREXIAN_BOLT);
    assert_eq!(game.current().kind, DecisionKind::Target);
    game.pick(Opt::Player(game.them));
    assert_eq!(game.s.player(game.me).life(), 1);
}

/// The life for the replicate payments is owed beside the life that the target adds: after 2 for
/// the spell and 2 for one payment, 3 of the 5 life left pay for targeting a player.
#[test]
fn a_granted_replicate_paid_with_life_leaves_the_life_a_target_costs() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.s.board().set_life(game.me, 9);
    game.give(game.me, DJINN_RULE.name, Zone::Battlefield);
    game.give(game.me, LIFE_TAX.name, Zone::Battlefield);
    let bolt = game.give(game.me, PHYREXIAN_BOLT.name, Zone::Hand);
    cast_spell(&mut game, bolt);
    // Three payments leave no life for a player, so their only target would be the creature.
    assert_eq!(greatest_offered(&mut game), 3);
    game.pick(Opt::Number(1));
    game.pick(Opt::Player(game.them));
    assert_eq!(game.s.player(game.me).life(), 2);

    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.s.board().set_life(game.me, 9);
    let djinn = game.give(game.me, DJINN_RULE.name, Zone::Battlefield);
    game.give(game.me, LIFE_TAX.name, Zone::Battlefield);
    let bolt = game.give(game.me, PHYREXIAN_BOLT.name, Zone::Hand);
    cast_spell(&mut game, bolt);
    game.pick(Opt::Number(3));
    // The creature is the only target left, so it is chosen without asking.
    assert_eq!(game.s.player(game.me).life(), 1);
    assert_eq!(game.s.object(djinn).zone(), Zone::Battlefield);
}

/// Each of two granted replicates has its own payments, and one question asks how much of them all
/// life pays for. Four symbols are more than a cost marks, so the prompt names their color.
#[test]
fn one_question_asks_the_life_for_two_granted_replicates() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..2 {
        game.give(game.me, DJINN_RULE.name, Zone::Battlefield);
    }
    for _ in 0..3 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let bolt = game.give(game.me, PHYREXIAN_BOLT.name, Zone::Hand);
    cast_spell(&mut game, bolt);
    game.pick(Opt::Number(0));
    // Two payments with mana and ten with life.
    assert_eq!(greatest_offered(&mut game), 12);
    game.pick(Opt::Number(3));
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    assert_eq!(greatest_offered(&mut game), 9);
    game.pick(Opt::Number(1));
    assert_eq!(life_offered(&mut game), [2, 3, 4].map(Opt::Number));
    let prompt = game.current().prompt;
    assert_eq!(prompt.cost, mana("{R}{R}{R}{R}"));
    let red = vellum_card::ManaColor::Red.index() as u16 + 1;
    assert_eq!((prompt.most, prompt.count), (4, red));
    game.pick(Opt::Number(2));
    game.pick(Opt::Player(game.them));
    assert_eq!(game.s.player(game.me).life(), 16);
    // The spell and a trigger for each granted replicate, which its caster puts in order.
    assert_eq!(game.current().kind, DecisionKind::TriggerOrder);
    game.choose(Choice(0));
    assert_eq!(game.s.stack().len(), 3);
}

/// A hybrid Phyrexian symbol is paid with either color or with life: three mana pay for {1}, for
/// the {1} of a payment, and for one of the two {R/G/P}.
#[test]
fn life_pays_a_granted_replicate_of_a_hybrid_phyrexian_symbol() {
    let mut game = casting_with_replicate(20, 3, &HYBRID_PHYREXIAN_DRAW);
    assert_eq!(life_offered(&mut game), [0, 1].map(Opt::Number));
    game.pick(Opt::Number(0));
    // Each payment takes {1} at least, and one mana is left.
    assert_eq!(game.current().prompt.purpose, Purpose::Replicate);
    assert_eq!(greatest_offered(&mut game), 1);
    game.pick(Opt::Number(1));
    // Only life can pay for the added symbol.
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(game.s.player(game.me).life(), 18);
    assert_eq!(game.s.stack().len(), 2);
}

/// A copy of a creature spell copies its additional costs (see CR 707.10).
#[test]
fn a_copied_creature_spell_keeps_its_paid_counters() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.give(game.me, CHORUS_RULE.name, Zone::Battlefield);
    for _ in 0..4 {
        game.give(game.me, MOUNTAIN.name, Zone::Battlefield);
    }
    let copier = game.give(game.me, COPY_CREATURE_SPELL.name, Zone::Hand);
    let creature = game.give(game.me, CHEAP_CREATURE.name, Zone::Hand);
    cast_spell(&mut game, creature);
    game.pick(Opt::Number(2));
    cast_spell(&mut game, copier);
    // Its only target is chosen without asking.
    game.pass_both();
    game.pass_both();
    game.pass_both();
    let token = (game
        .s
        .zone(ZoneKey::Of(game.me, Zone::Battlefield))
        .sorted(|slot| slot)
        .into_iter())
    .find(|&slot| slot != creature && game.s.counters(slot).get(CounterKind::PlusOne) == 2);
    assert!(token.is_some());
}
