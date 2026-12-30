//! Dice rolled outside an effect's instructions: as an ability's cost is paid (see [CR 601.2h]) and
//! as a permanent enters (see [CR 614.12]).
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
//! [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412

use vellum_card::prelude::*;

use super::super::cast::cast;
use super::{ADVANTAGE, Game, WATCHER, game, life, rolled, settle_triggers};
use crate::facade::card::ObjectAbility;
use crate::facade::chance::{Chance, Random};
use crate::facade::ids::Slot;
use crate::facade::{DecisionKind, Opt};

/// "Roll a d8: You gain X life, where X is the result."
pub(super) static PRICED: CardDef = card(
    "Test Priced Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::activated(Cost::of_parts(&[CostPart::RollDie(8)])).effect(&Effect::GainLife {
                player: you(),
                amount: Amount::X,
            }),
        ])],
);

/// "As this creature enters, roll three d6. It enters with a number of +1/+1 counters on it equal to
/// the total of those results."
pub(super) static GROWER: CardDef = card(
    "Test Grower",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(0, 0)
        .abilities(&[Ability::replacing(
            &Replacement::enters_with_rolled_counters(&Amount::Fixed(3), 6),
        )])],
);

fn activate(game: &mut Game, roller: Slot) {
    game.pick(Opt::Activate {
        slot: roller,
        ability: ObjectAbility::own(0),
    });
}

/// The die is rolled as the cost is paid, so the result is known while the ability is still on the
/// stack, and a trigger on the roll resolves before it. Two activations keep a result each.
#[test]
fn a_roll_paid_as_a_cost_is_the_abilitys_x() {
    let (mut game, roller) = game(PRICED.name, &[3, 7]);
    let before = life(&game);
    activate(&mut game, roller);
    assert_eq!(rolled(&mut game), [(8, 3)]);
    activate(&mut game, roller);
    assert_eq!(rolled(&mut game), [(8, 7)]);
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(life(&game), before);
    game.pass_both();
    assert_eq!(life(&game) - before, 7);
    game.pass_both();
    assert_eq!(life(&game) - before, 10);
}

/// CR 706.6: with a die to ignore, only the higher is the result and only it is heard.
#[test]
fn a_roll_paid_as_a_cost_has_advantage_and_triggers_once() {
    let (mut game, roller) = game(PRICED.name, &[3, 7]);
    game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
    game.give(game.me, WATCHER.name, Zone::Battlefield);
    let before = life(&game);
    activate(&mut game, roller);
    assert_eq!(rolled(&mut game), [(8, 7)]);
    settle_triggers(&mut game);
    assert_eq!(life(&game) - before, 17);
}

/// A save records the roll as it is paid, and a replay pays with the recorded result.
#[test]
fn a_recorded_payment_replays() {
    let (mut live, roller) = game(PRICED.name, &[]);
    live.x.events.set_chance(Some(Chance::default()));
    activate(&mut live, roller);
    let record = live.x.events.take_chance().unwrap().take();
    let [
        Random::Roll {
            player,
            sides,
            result,
        },
    ] = record[..]
    else {
        panic!("one roll recorded: {record:?}");
    };
    let other = result % 8 + 1;
    for result in [result, other] {
        let (mut replay, roller) = game(PRICED.name, &[]);
        let before = life(&replay);
        let mut chance = Chance::default();
        chance.replay(vec![Random::Roll {
            player,
            sides,
            result,
        }]);
        replay.x.events.set_chance(Some(chance));
        activate(&mut replay, roller);
        replay.pass_both();
        assert_eq!(life(&replay) - before, i64::from(result));
    }
}

/// The dice of one entry are one roll to "one or more dice", and their total is the counters.
#[test]
fn dice_rolled_as_a_permanent_enters_are_one_roll() {
    for (advantage, rolls, size) in [(false, &[2, 5, 4][..], 11), (true, &[2, 5, 4, 1], 11)] {
        let (mut game, _) = game(WATCHER.name, rolls);
        if advantage {
            game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
        }
        let before = life(&game);
        let card = game.give(game.me, GROWER.name, Zone::Hand);
        game.pick(cast(card));
        game.pass_both();
        settle_triggers(&mut game);
        let power = vellum_kernel::Number::to_i64(game.s.power(&game.t, card));
        assert_eq!(power, size);
        let results: Vec<i64> = rolled(&mut game).into_iter().map(|(_, r)| r).collect();
        assert_eq!(results, [5, 4, 2]);
        assert_eq!(life(&game) - before, 10);
    }
}
