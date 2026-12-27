//! What an ability gives for each 1 damage "prevented this way" (CR 615.5) where a stack of tokens
//! deals the damage or is dealt it.

use super::*;
use vellum_card::definition::card;
use vellum_card::prelude::creature_you_control;
use vellum_card::{CounterKind, Objects, Zone as CardZone};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::state::ZoneKey;

const YOUR_CREATURES: Objects = Objects::All {
    zone: CardZone::Battlefield,
    filter: creature_you_control(),
};

/// "If damage would be dealt to a creature you control, prevent that damage. Put a +1/+1 counter
/// on that creature for each 1 damage prevented this way."
static GROVE: CardDef = card(
    "Test Grove",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(
            &Replacement::prevents_damage_for_counters_on_damaged(
                &DamageMatch {
                    source: Filter::Any,
                    to: Some(Recipients::Permanents(YOUR_CREATURES)),
                    combat: None,
                },
                CounterKind::PlusOne,
            ),
        )])],
);
/// "If damage would be dealt to you, prevent that damage. You gain life equal to the damage
/// prevented this way."
static SPRING: CardDef = card(
    "Test Spring",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(
            &Replacement::prevents_damage_to_gain_life(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Players(Players::You)),
                combat: None,
            }),
        )])],
);
/// "At the beginning of your end step, this deals 2 damage to each creature."
static PULSE: CardDef = card(
    "Test Pulse",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
                &Effect::DealDamage {
                    to: Recipients::Permanents(Objects::All {
                        zone: CardZone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                    }),
                    amount: Amount::Fixed(2),
                },
            ),
        ])],
);
static BRUTE: CardDef = card(
    "Test Brute",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(5, 5)],
);
static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &KNIGHT_TOKEN,
    &TRAMPLER_5,
    &DEATHTOUCH_2_2,
    &BRUTE,
    &GROVE,
    &SPRING,
    &PULSE,
]);
const CARDS_DECK: &Decklist = &[
    (46, "Plains"),
    (4, "Beast"),
    (2, "Viper"),
    (2, "Test Brute"),
    (2, "Test Grove"),
    (2, "Test Spring"),
    (2, "Test Pulse"),
];

/// How many Knight Tokens `player` controls with each number of +1/+1 counters, as pairs of the
/// counters and the tokens, fewest counters first.
fn knights(g: &LargeGame, player: crate::facade::ids::Seat) -> Vec<(u64, u64)> {
    let theirs = g.s.zone(ZoneKey::Of(player, Zone::Battlefield));
    let knights = theirs.filter(|slot| g.s.definition_name(&g.t, slot) == KNIGHT_TOKEN.name);
    knights.sorted(|slot| {
        let counters = g.s.counters_of(slot, CounterKind::PlusOne).to_u64();
        (counters, g.s.multiplicity(slot))
    })
}

/// The Knight Tokens of a stack of `count` once it blocks the attacker `name` and its damage was
/// prevented for counters.
fn blocking(name: &str, count: u64) -> Vec<(u64, u64)> {
    let mut g = LargeGame::with(&CARDS, CARDS_DECK, 1);
    let (attacker, defender) = (g.attacker, g.defender());
    g.put_card(defender, GROVE.name);
    let beast = g.put_card(attacker, name);
    let stack = g.put_token_stack(defender, &KNIGHT_TOKEN, count);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::attack(beast));
    g.finish_attackers();
    while let Step::Decide(d) = g.step()
        && d.kind != DecisionKind::Blocker
    {
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
    let (blockers, beast) = (g.s.permanent_at(stack), g.s.permanent_at(beast));
    let blockers = blockers.unwrap();
    g.s.declare_blocker(blockers);
    g.s.block(blockers, beast.unwrap()).unwrap();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    knights(&g, defender)
}

/// The attacker assigns lethal damage to one blocker after another, as it must to have the rest
/// trample over, so the tokens are dealt 2 each and the last what is left.
#[test]
fn combat_damage_to_a_stack_of_blockers_spreads_its_counters() {
    assert_eq!(blocking(TRAMPLER_5.name, 3), [(1, 1), (2, 2)]);
    assert_eq!(blocking(TRAMPLER_5.name, 4), [(0, 1), (1, 1), (2, 2)]);
    // Without trample, all 5 damage is dealt to the two blockers.
    assert_eq!(blocking(BRUTE.name, 2), [(2, 1), (3, 1)]);
    // 1 damage is lethal from a creature with deathtouch.
    assert_eq!(blocking(DEATHTOUCH_2_2.name, 3), [(0, 1), (1, 2)]);
}

/// Each token is dealt damage of its own.
#[test]
fn damage_to_each_creature_puts_counters_on_each_token_of_a_stack() {
    let mut g = LargeGame::with(&CARDS, CARDS_DECK, 1);
    let a = g.attacker;
    g.put_card(a, GROVE.name);
    g.put_card(a, PULSE.name);
    g.put_token_stack(a, &KNIGHT_TOKEN, 3);
    while let Step::Decide(_) = g.step()
        && g.s.turn().active() == a
    {
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
    assert_eq!(knights(&g, a), [(2, 3)]);
}

/// The damage of every token of the stack is prevented, and the life is one total.
#[test]
fn life_is_gained_for_the_damage_of_every_token_of_a_stack() {
    let mut g = LargeGame::with(&CARDS, CARDS_DECK, 1);
    let (attacker, defender) = (g.attacker, g.defender());
    g.put_card(defender, SPRING.name);
    let stack = g.put_token_stack(attacker, &KNIGHT_TOKEN, 1_000);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    assert_eq!(g.s.player(defender).life(), 20 + 2_000);
}
