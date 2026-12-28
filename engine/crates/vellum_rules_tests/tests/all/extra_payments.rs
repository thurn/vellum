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
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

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
