//! "Whenever a source you control deals damage, if at least one permanent or player was dealt exactly
//! 2 of that damage" of a stack of alike tokens. Each token is a source of its own, and the ability
//! of one token has that token alone deal its damage.

use vellum_card::DamageInstruction;
use vellum_card::effect::build::this;
use vellum_card::{Amount, Recipients};

use super::*;

const ARTIFACT_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::Types(Types::ARTIFACT)),
);

/// "Whenever an artifact enters, this creature deals [n] damage to each opponent."
macro_rules! pinger_token {
    ($name:expr, $n:expr) => {
        creature_card!(
            $name,
            &[Ability::triggered(&ARTIFACT_ENTERS).effect(&Effect::Damage(
                DamageInstruction::DealDamageFrom {
                    from: this(),
                    to: &Recipients::Players(Players::EachOpponent),
                    amount: Amount::Fixed($n),
                }
            ))],
        )
    };
}

static TWO_TOKEN: CardDef = pinger_token!("Test Two Token", 2);
static FOUR_TOKEN: CardDef = pinger_token!("Test Four Token", 4);

static RELIC_TOKEN: CardDef = CardDef {
    name: "Test Relic Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever a source you control deals damage, if at least one permanent or player was dealt
/// exactly 2 of that damage, you gain 1 life."
static WATCHER: CardDef = CardDef {
    tokens: &[&TWO_TOKEN, &FOUR_TOKEN, &RELIC_TOKEN],
    ..ench_card!(
        "Test Exact Watcher",
        &[Ability::triggered(
            &const { Trigger::deals_exactly_to_any(Subject::A(Filter::Whose(&Players::You)), 2) }
        )
        .effect(&gain_life(you(), 1))],
    )
};

/// "Whenever an artifact enters, each creature deals damage to itself equal to its power."
static RECKONING: CardDef = ench_card!(
    "Test Reckoning",
    &[Ability::triggered(&ARTIFACT_ENTERS).effect(&Effect::Damage(
        DamageInstruction::DealDamageToThemselves(permanents(Filter::Types(Types::CREATURE)))
    ))],
);

/// "Whenever a source you control deals damage, if at least one permanent or player was dealt
/// exactly 1 of that damage, you gain 1 life."
static ONE_WATCHER: CardDef = CardDef {
    tokens: &[&SOLDIER_TOKEN, &RELIC_TOKEN],
    ..ench_card!(
        "Test One Watcher",
        &[Ability::triggered(
            &const { Trigger::deals_exactly_to_any(Subject::A(Filter::Whose(&Players::You)), 1) }
        )
        .effect(&gain_life(you(), 1))],
    )
};

static CARDS: CardTable = CardTable::new(&[&LAND, &WATCHER, &ONE_WATCHER, &RECKONING]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Exact Watcher"),
    (4, "Test One Watcher"),
    (4, "Test Reckoning"),
];

/// Both life totals after an artifact enters beside two alike `tokens` and `permanents` of P0's.
fn after(token: &'static CardDef, permanents: &[&'static CardDef]) -> (i64, i64) {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    create_tokens_via_rules(&t, &mut s, Seat::P0, token, 2);
    for card in permanents {
        put_card(&t, &mut s, Seat::P0, card, Zone::Battlefield);
    }
    create_tokens_via_rules(&t, &mut s, Seat::P0, &RELIC_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    (s.player(Seat::P0).life(), s.player(Seat::P1).life())
}

#[test]
fn the_2_damage_of_each_token_of_a_stack_is_exactly_2() {
    assert_eq!(after(&TWO_TOKEN, &[&WATCHER]), (22, 16));
}

#[test]
fn the_4_damage_of_each_token_of_a_stack_of_two_is_not_2() {
    assert_eq!(after(&FOUR_TOKEN, &[&WATCHER]), (20, 12));
}

#[test]
fn each_token_that_deals_damage_to_itself_is_a_source() {
    assert_eq!(after(&SOLDIER_TOKEN, &[&ONE_WATCHER, &RECKONING]), (22, 20));
}
