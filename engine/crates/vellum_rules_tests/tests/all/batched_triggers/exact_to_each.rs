//! "Whenever another source you control deals exactly 1 damage to a permanent or player, this deals
//! 2 damage to that permanent or player." Each permanent and each player that one source damages is
//! an event of its own (see [CR 603.2c]): "it can trigger repeatedly if one event contains multiple
//! occurrences." The ability keeps which of them it was.
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_card::DamageInstruction;
use vellum_card::effect::build::this;
use vellum_card::{Amount, Recipients};

use super::*;

const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));

static WALL_TOKEN: CardDef = CardDef {
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(9),
        ..Face::EMPTY
    }],
    ..creature_card!("Test Wall Token", &[])
};

static RELIC_TOKEN: CardDef = CardDef {
    name: "Test Relic Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever an artifact enters, this enchantment deals [n] damage to each creature and each
/// opponent."
macro_rules! sweeper {
    ($name:expr, $n:expr) => {
        CardDef {
            tokens: &[&WALL_TOKEN, &SOLDIER_TOKEN, &RELIC_TOKEN],
            ..ench_card!(
                $name,
                &[Ability::triggered(&Trigger::of(
                    TriggerEvent::Enters,
                    Subject::A(Filter::Types(Types::ARTIFACT)),
                ))
                .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: this(),
                    to: &Recipients::Both(Players::EachOpponent, CREATURES),
                    amount: Amount::Fixed($n),
                }))],
            )
        }
    };
}

static ONE_SWEEPER: CardDef = sweeper!("Test One Sweeper", 1);
static TWO_SWEEPER: CardDef = sweeper!("Test Two Sweeper", 2);

/// Its own 1 damage does not trigger it, as it is not "another source", and neither does the 2 that
/// it deals.
static GUNNER: CardDef = ench_card!(
    "Test Gunner",
    &[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::Types(Types::ARTIFACT)),
        ))
        .effect(&deal_damage_to(Players::EachOpponent, 1)),
        Ability::triggered(
            &const {
                Trigger::deals_exactly_to_each(Subject::Another(Filter::Whose(&Players::You)), 1)
            }
        )
        .effect(&Effect::DealDamage {
            to: Recipients::DAMAGED,
            amount: Amount::Fixed(2),
        }),
    ],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ONE_SWEEPER, &TWO_SWEEPER, &GUNNER]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test One Sweeper"),
    (4, "Test Two Sweeper"),
    (4, "Test Gunner"),
];

/// P1's life total and the damage on each of P1's three Walls after P0's `sweeper` deals its damage
/// beside P0's Gunner. P1 also has a 1/1 Soldier.
fn after(sweeper: &'static CardDef, gunners: u8) -> (i64, Vec<u64>) {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    put_card(&t, &mut s, Seat::P0, sweeper, Zone::Battlefield);
    for _ in 0..gunners {
        put_card(&t, &mut s, Seat::P0, &GUNNER, Zone::Battlefield);
    }
    create_tokens_via_rules(&t, &mut s, Seat::P1, &WALL_TOKEN, 3);
    create_tokens_via_rules(&t, &mut s, Seat::P1, &SOLDIER_TOKEN, 1);
    create_tokens_via_rules(&t, &mut s, Seat::P0, &RELIC_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    let walls: Vec<_> = (s.battlefield().iter().copied())
        .filter(|&slot| s.definition_name(&t, slot) == WALL_TOKEN.name)
        .collect();
    let mut damage = Vec::new();
    for wall in walls {
        for _ in 0..s.multiplicity(wall) {
            damage.push(vellum_kernel::UnsignedNumber::to_u64(
                s.object(wall).damage(),
            ));
        }
    }
    (s.player(Seat::P1).life(), damage)
}

/// Each Wall is dealt 1 and then 2, and so is the player, who also loses 1 to the Gunner itself. The
/// Soldier has died before the ability about it resolves, and its controller is dealt nothing for it.
#[test]
fn each_permanent_and_player_dealt_exactly_1_is_dealt_2_more() {
    assert_eq!(after(&ONE_SWEEPER, 1), (16, vec![3; 3]));
}

#[test]
fn damage_of_another_size_triggers_nothing() {
    assert_eq!(after(&TWO_SWEEPER, 1), (17, vec![2; 3]));
}

#[test]
fn two_such_abilities_are_about_the_same_token_each_time() {
    assert_eq!(after(&ONE_SWEEPER, 2).1, vec![5; 3]);
}
