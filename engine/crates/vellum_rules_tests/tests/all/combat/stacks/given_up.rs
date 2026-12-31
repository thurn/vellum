//! What a player gives up for a cost from among a stack of identical tokens: one token at a time,
//! and every token counts toward the number the cost asks for (see CR 118.3).

use super::*;
use crate::facade::bitboard::Bitboard;
use vellum_card::effect::build::{lose_life, target};
use vellum_card::{
    AbilityCost, AbilitySources, Chosen, CostAction, CostedAbilities, Measure, ObjectAbility,
    SpecIx, TargetKind, TargetSpec,
};
use vellum_kernel::state::{CounterKind, ZoneKey};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

const fn sacrificed(n: u8) -> CostPart {
    CostPart::Chosen(
        CostAction::Sacrifice,
        Chosen {
            zone: Zone::Battlefield,
            filter: CREATURE,
            other: false,
            measure: Measure::Count(n),
        },
    )
}

/// "{0}: Each opponent loses 3 life unless they sacrifice a creature."
static ONE: CardDef = vellum_card::card(
    "Test Levy",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Unless {
            effect: &lose_life(Players::EachOpponent, 3),
            player: Players::EachOpponent,
            cost: Cost::part(&sacrificed(1)),
        })])],
);

/// "{0}: Target opponent loses 3 life unless they sacrifice two creatures, pay 1 life and have
/// an opponent draw a card."
static TWO: CardDef = vellum_card::card(
    "Test Double Levy",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::opponent())
            .effect(&Effect::Unless {
                effect: &lose_life(Players::Target(SpecIx::new(0)), 3),
                player: Players::Target(SpecIx::new(0)),
                cost: Cost::of_parts(&[
                    sacrificed(2),
                    CostPart::Life(1),
                    CostPart::TargetOpponentDraws(1),
                ]),
            })])],
);

/// "{0}: Tap target creature."
static POKE: CardDef = vellum_card::card(
    "Test Poke",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::permanent(CREATURE))
            .effect(&Effect::Tap(target()))])],
);

/// "Ward—Blight 1."
static WARDED: CardDef = vellum_card::card(
    "Test Warded",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(&[Ability::ward(Cost::blight(1))])],
);

/// "Activated abilities your opponents activate that target a creature cost {2} more."
static WARDING: CardDef = vellum_card::card(
    "Test Warding",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
            Players::EachOpponent,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: true,
                less: 0,
                min_mana: 0,
                more: 2,
                only: CostedAbilities::Any,
                targeting: Some(&CREATURE),
            },
        ))])],
);

/// "{1}: Tap two target creatures."
static SNARE: CardDef = vellum_card::card(
    "Test Snare",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::mana(ManaCost::generic(1)))
            .target(&TargetSpec::exactly(2, TargetKind::Permanent, CREATURE))
            .effect(&Effect::Tap(target()))])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &ONE, &TWO, &POKE, &WARDED, &WARDING, &SNARE, &BRUTE]);
static BRUTE: CardDef = vellum_card::card(
    "Test Brute",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(4, 4)],
);
const HELD: &Decklist = &[
    (40, "Plains"),
    (4, "Test Levy"),
    (4, "Test Double Levy"),
    (4, "Test Poke"),
    (4, "Test Warded"),
    (4, "Test Warding"),
    (4, "Test Snare"),
    (4, "Test Brute"),
];

const ABILITY: ObjectAbility = ObjectAbility::own(0);

/// Activates `source` and answers every question until the stack is empty: with `target` as a
/// target, yes to paying, and the token stack wherever it is offered.
fn answered(g: &mut LargeGame, source: LargeSlot, target: Option<LargeSlot>, stack: LargeSlot) {
    g.pick(
        DecisionKind::Priority,
        Opt::Activate {
            slot: source,
            ability: ABILITY,
        },
    );
    while let Step::Decide(d) = g.step()
        && !(d.kind == DecisionKind::Priority && g.s.stack().is_empty())
    {
        // A pick is asked as a set of objects, and any other question as options.
        let target = target.filter(|_| d.kind == DecisionKind::Target);
        let wanted = [
            target.map(Opt::Object),
            Some(Opt::Yes),
            Some(Opt::Object(stack)),
        ];
        let choice = (wanted.iter().flatten())
            .find_map(|&wanted| {
                (0..d.len()).position(|i| {
                    let c = Choice(i as u16);
                    let object = d.candidates.object(c).map(Opt::Object);
                    d.candidates.option(c).or(object) == Some(wanted)
                })
            })
            .unwrap_or(0);
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(choice as u16));
    }
}

/// The defender holds a stack of three tokens, and a lone creature where `brute` says so. The
/// attacker activates `levy`, and the defender pays with the stack.
fn paid(levy: &CardDef, brute: bool) -> LargeGame {
    let mut g = LargeGame::with(&CARDS, HELD, 3);
    let (a, defender) = (g.attacker, g.defender());
    let source = g.put_card(a, levy.name);
    if brute {
        g.put_card(defender, BRUTE.name);
    }
    let stack = g.put_token_stack(defender, &KNIGHT_TOKEN, 3);
    answered(&mut g, source, None, stack);
    g
}

/// The tokens `player` controls.
fn tokens(g: &LargeGame, player: crate::facade::ids::Seat) -> Bitboard<LargeSlot> {
    let theirs = g.s.zone(ZoneKey::Of(player, Zone::Battlefield));
    theirs.filter(|slot| g.s.definition_name(&g.t, slot) == KNIGHT_TOKEN.name)
}

/// How many of the defender's tokens are left, and their life.
fn left(g: &LargeGame) -> (u64, i64) {
    let defender = g.defender();
    let count = g.s.each_token(tokens(g, defender)).count();
    (count, g.s.player(defender).life())
}

#[test]
fn one_token_of_a_stack_is_sacrificed_beside_another_creature() {
    assert_eq!(left(&paid(&ONE, true)), (2, 20));
}

#[test]
fn the_tokens_of_one_stack_pay_a_sacrifice_of_two() {
    assert_eq!(left(&paid(&TWO, false)), (1, 19));
}

#[test]
fn blight_puts_its_counter_on_one_token_of_a_stack() {
    let mut g = LargeGame::with(&CARDS, HELD, 3);
    let (a, defender) = (g.attacker, g.defender());
    let poke = g.put_card(a, POKE.name);
    g.put_card(a, BRUTE.name);
    let warded = g.put_card(defender, WARDED.name);
    let stack = g.put_token_stack(a, &KNIGHT_TOKEN, 3);
    answered(&mut g, poke, Some(warded), stack);
    let countered = tokens(&g, a).filter(|slot| g.s.counters(slot).get(CounterKind::MinusOne) > 0);
    assert_eq!(g.s.each_token(countered).count(), 1);
}

/// Both targets may be tokens of one stack, so each pays the increase that targeting it brings.
#[test]
fn two_targets_from_one_stack_both_count_toward_what_an_ability_costs() {
    for (lands, offered) in [(1, false), (3, true)] {
        let mut g = LargeGame::with(&CARDS, HELD, 3);
        let (a, defender) = (g.attacker, g.defender());
        let snare = g.put_card(a, SNARE.name);
        g.put_card(defender, WARDING.name);
        g.put_token_stack(defender, &KNIGHT_TOKEN, 2);
        for _ in 0..lands {
            g.put_card(a, "Plains");
        }
        let d = g.expect(DecisionKind::Priority);
        let activate = Opt::Activate {
            slot: snare,
            ability: ABILITY,
        };
        assert_eq!(
            LargeGame::options(&d).contains(&activate),
            offered,
            "with {lands} lands"
        );
    }
}
