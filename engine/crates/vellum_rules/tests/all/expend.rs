//! Expend triggers: "whenever you expend N" (CR 700.14).
//!
//! An expend-4 permanent gains its controller 10 life and an expend-8 permanent gains its
//! controller 100 life, so a life total counts each threshold separately.

use vellum_card::effect::build::{gain_life, target, you};
use vellum_card::{
    Ability, Amount, CardDef, Cost, Effect, Face, Filter, ManaCost, Players, RuleChange, SpellCost,
    TargetSpec, Trigger, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

/// "Whenever you expend 4, you gain 10 life." Costs `{5}` so casting it crosses 4 before it
/// enters the battlefield.
static EXPEND_4: CardDef = card(
    "Test Expend Four",
    &Face::EMPTY
        .cost(ManaCost::generic(5))
        .types(Types::CREATURE)
        .power_toughness(4, 5)
        .abilities(&[
            Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&gain_life(you(), 10))
        ]),
);

/// "Whenever you expend 8, you gain 100 life."
static EXPEND_8: CardDef = card(
    "Test Expend Eight",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::expends(Players::You, 8)).effect(&gain_life(you(), 100))
        ]),
);

/// "Spells you cast cost {1} less to cast."
static REDUCER: CardDef = card(
    "Test Reducer",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))]),
);

/// "{4}: You gain 1 life." Activated ability that spends 4 mana without casting a spell.
static SINK: CardDef = card(
    "Test Mana Sink",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::mana(ManaCost::generic(4))).effect(&gain_life(you(), 1))
        ]),
);

static SPELL_1: CardDef = card(
    "Test One",
    &Face::EMPTY
        .cost(ManaCost::generic(1))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()]),
);

static SPELL_3: CardDef = card(
    "Test Three",
    &Face::EMPTY
        .cost(ManaCost::generic(3))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()]),
);

static SPELL_4: CardDef = card(
    "Test Four",
    &Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()]),
);

static SPELL_8: CardDef = card(
    "Test Eight",
    &Face::EMPTY
        .cost(ManaCost::generic(8))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()]),
);

/// Free instant that copies target instant or sorcery spell.
static COPIER: CardDef = card(
    "Test Copier",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&Effect::CopySpell {
                spells: target(),
                count: Amount::Fixed(1),
                except: None,
                new_targets: false,
                controller: Players::You,
            })]),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &EXPEND_4, &EXPEND_8, &REDUCER, &SINK, &SPELL_1, &SPELL_3, &SPELL_4, &SPELL_8, &COPIER,
]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Expend Four"),
    (1, "Test Expend Eight"),
    (1, "Test Reducer"),
    (1, "Test Mana Sink"),
    (3, "Test One"),
    (2, "Test Three"),
    (2, "Test Four"),
    (1, "Test Eight"),
    (2, "Test Copier"),
];

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

fn give_lands(g: &mut Game, player: Seat, count: usize) {
    for _ in 0..count {
        g.give(player, LAND.name, Zone::Battlefield);
    }
}

fn resolve_from_hand(g: &mut Game, spell: Slot) {
    g.pick(cast(spell));
    while !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
}

fn cast_and_resolve(g: &mut Game, player: Seat, name: &str) {
    let spell = g.give(player, name, Zone::Hand);
    resolve_from_hand(g, spell);
}

#[test]
fn casting_five_mana_expend_permanent_crosses_four_before_it_enters() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.main(me);
    give_lands(&mut g, me, 8);
    let before = life(&g, me);

    // Casting the 5-mana creature spends 5 mana before it enters the battlefield.
    cast_and_resolve(&mut g, me, EXPEND_4.name);
    assert_eq!(life(&g, me), before);

    // Casting another spell later that turn goes from 5 to 6, never crossing 4 again.
    cast_and_resolve(&mut g, me, SPELL_1.name);
    assert_eq!(life(&g, me), before);
}

#[test]
fn three_mana_then_one_mana_triggers_expend_four_once() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g.give(me, EXPEND_4.name, Zone::Battlefield);
    give_lands(&mut g, me, 8);
    let before = life(&g, me);

    cast_and_resolve(&mut g, me, SPELL_3.name);
    assert_eq!(life(&g, me), before);

    cast_and_resolve(&mut g, me, SPELL_1.name);
    assert_eq!(life(&g, me), before + 10);

    // Spending 4 more mana in the same turn does not trigger expend 4 a second time.
    cast_and_resolve(&mut g, me, SPELL_4.name);
    assert_eq!(life(&g, me), before + 10);
}

#[test]
fn eight_mana_spell_triggers_expend_four_and_eight_once_each() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g.give(me, EXPEND_4.name, Zone::Battlefield);
    g.give(me, EXPEND_8.name, Zone::Battlefield);
    give_lands(&mut g, me, 8);
    let before = life(&g, me);

    cast_and_resolve(&mut g, me, SPELL_8.name);
    assert_eq!(life(&g, me), before + 110);
}

#[test]
fn cost_reduction_counts_only_mana_actually_spent() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g.give(me, EXPEND_4.name, Zone::Battlefield);
    g.give(me, REDUCER.name, Zone::Battlefield);
    give_lands(&mut g, me, 6);
    let before = life(&g, me);

    // The 4-mana spell is reduced to {3}, so only 3 mana is spent: expend 4 does not trigger.
    cast_and_resolve(&mut g, me, SPELL_4.name);
    assert_eq!(life(&g, me), before);

    // The 1-mana spell is reduced to {0}: still only 3 mana spent.
    cast_and_resolve(&mut g, me, SPELL_1.name);
    assert_eq!(life(&g, me), before);

    // The 3-mana spell is reduced to {2}: total rises from 3 to 5, crossing 4.
    cast_and_resolve(&mut g, me, SPELL_3.name);
    assert_eq!(life(&g, me), before + 10);
}

#[test]
fn copy_of_spell_adds_no_mana_spent() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g.give(me, EXPEND_4.name, Zone::Battlefield);
    give_lands(&mut g, me, 3);
    let before = life(&g, me);

    let spell = g.give(me, SPELL_3.name, Zone::Hand);
    let copier = g.give(me, COPIER.name, Zone::Hand);
    // Cast the 3-mana spell, hold priority and copy it for free.
    g.pick(cast(spell));
    g.pick(cast(copier));
    while !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
    // Only the 3 mana spent on the original spell counts; the copy adds nothing.
    assert_eq!(life(&g, me), before);
}

#[test]
fn activated_ability_mana_adds_no_mana_spent() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g.give(me, EXPEND_4.name, Zone::Battlefield);
    let sink = g.give(me, SINK.name, Zone::Battlefield);
    give_lands(&mut g, me, 4);
    let before = life(&g, me);

    g.pick(Opt::Activate {
        slot: sink,
        ability: vellum_card::ObjectAbility::own(0),
    });
    while !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
    // The activated ability gained 1 life, and its 4 mana did not trigger expend 4.
    assert_eq!(life(&g, me), before + 1);
}

#[test]
fn next_turn_starts_expend_count_at_zero() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g.give(me, EXPEND_4.name, Zone::Battlefield);
    give_lands(&mut g, me, 4);
    let before = life(&g, me);

    cast_and_resolve(&mut g, me, SPELL_3.name);
    assert_eq!(life(&g, me), before);

    // The next turn resets the mana-spent-on-spells tally to 0.
    g.s.begin_turn(&g.t).unwrap();
    give_lands(&mut g, me, 4);
    cast_and_resolve(&mut g, me, SPELL_1.name);
    assert_eq!(life(&g, me), before);

    // Spending 3 more on the new turn reaches 4 and triggers expend 4.
    cast_and_resolve(&mut g, me, SPELL_3.name);
    assert_eq!(life(&g, me), before + 10);
}

#[test]
fn expends_zero_is_rejected_by_card_check() {
    static BAD_FACE: Face = Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::expends(Players::You, 0)).effect(&gain_life(you(), 1))
        ]);
    let bad = CardDef {
        name: "Test Bad Expend",
        shape: vellum_card::definition::Shape::Single,
        faces: std::slice::from_ref(&BAD_FACE),
        tokens: &[],
    };
    assert_eq!(bad.check(), Err(vellum_card::check::Malformed::Expends));
}
