//! Dice rolled as one group ([`ChoiceEffect::RollGroup`]): the results each player retains, the bonus
//! added to them ([CR 706.2]), an ignored die ([CR 706.6]) and the players tied for the highest.
//!
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
//! [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066

use vellum_card::ChoiceEffect;
use vellum_card::prelude::*;

use super::{
    ADVANTAGE, DecisionKind, Event, Game, Opt, WATCHER, game, life, roll, rolled, settle_triggers,
};

/// A creature that rolls `count` six-sided dice for each of `players` as one group, adds 3 and
/// gains its controller life equal to the result.
macro_rules! group_roller {
    ($name:literal, $players:expr, $count:literal, $highest_only:literal) => {
        card(
            $name,
            &[Face::EMPTY
                .cost(ManaCost::NONE)
                .types(Types::CREATURE)
                .power_toughness(1, 1)
                .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Choice(
                    ChoiceEffect::RollGroup(vellum_card::GroupRoll {
                        players: $players,
                        count: Amount::Fixed($count),
                        sides: 6,
                        bonus: Amount::Fixed(3),
                        highest_only: $highest_only,
                        then: &[Effect::GainLife {
                            player: you(),
                            amount: Amount::ThatMany,
                        }],
                    }),
                ))])],
        )
    };
}

/// "{0}: Roll two d6 and add 3. You gain life equal to the result."
pub(super) static SUMMED: CardDef = group_roller!("Test Summed Roller", Players::You, 2, false);

/// "{0}: Roll three d6, ignore all but the highest roll and add 3. You gain life equal to the
/// result."
pub(super) static HIGHEST: CardDef = group_roller!("Test Highest Roller", Players::You, 3, true);

/// "{0}: Roll no d6 and add 3. You gain life equal to the result."
pub(super) static NO_DICE: CardDef = group_roller!("Test Empty Roller", Players::You, 0, true);

/// "{0}: Each player rolls a d6 and adds 3. You gain life equal to the highest result."
pub(super) static EVERYONE: CardDef =
    group_roller!("Test Group Roller", Players::EachPlayer, 1, false);

/// "{0}: Each player rolls a d6. Each player who had the highest result loses 5 life."
pub(super) static TOP_ROLLERS: CardDef = card(
    "Test Top Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(
            &[Ability::activated(Cost::NONE).effect(&Effect::each_rolls_d(
                Players::EachPlayer,
                6,
                &[lose_life(Players::HighestRollers, 5)],
            ))],
        )],
);

/// "{0}: Roll two d6 and choose one result. You may gain life equal to that result. Then each
/// opponent loses life equal to the other result."
pub(super) static ASSIGNER: CardDef = card(
    "Test Pair Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Choice(
            ChoiceEffect::RollGroup(vellum_card::GroupRoll {
                players: Players::You,
                count: Amount::Fixed(2),
                sides: 6,
                bonus: Amount::Fixed(0),
                highest_only: false,
                then: &[Effect::assign_pair(
                    &may(
                        you(),
                        &Effect::GainLife {
                            player: you(),
                            amount: Amount::ThatMany,
                        },
                    ),
                    &Effect::LoseLife {
                        player: each_opponent(),
                        amount: Amount::ThatMany,
                    },
                )],
            }),
        ))])],
);

/// CR 706.2: modifiers "add to or subtract from the natural result". A group's bonus is added once,
/// to the dice its player retains, and a die ignored is no event and heard by nothing (see CR
/// 706.6). A group is one roll to "one or more dice".
#[test]
fn a_group_adds_its_bonus_once_to_the_dice_retained() {
    for (roller_name, advantage, rolls, gained, events) in [
        (SUMMED.name, false, &[2, 5][..], 10, &[5, 2][..]),
        (SUMMED.name, true, &[2, 5, 1], 10, &[5, 2]),
        // The one die retained has the bonus in its result.
        (HIGHEST.name, false, &[2, 5, 4], 8, &[8]),
        (HIGHEST.name, true, &[2, 5, 4, 6], 9, &[9]),
    ] {
        let (mut game, roller) = game(roller_name, rolls);
        game.give(game.me, WATCHER.name, Zone::Battlefield);
        if advantage {
            game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
        }
        let before = life(&game);
        roll(&mut game, roller);
        settle_triggers(&mut game);
        assert_eq!(life(&game) - before, gained + 10, "{roller_name} {rolls:?}");
        let results: Vec<i64> = rolled(&mut game).into_iter().map(|(_, r)| r).collect();
        assert_eq!(results, events, "{roller_name} {rolls:?}");
    }
}

/// With no dice there is no result to add the bonus to, and nobody rolled.
#[test]
fn a_group_of_no_dice_comes_to_zero() {
    let (mut game, roller) = game(NO_DICE.name, &[6]);
    game.give(game.me, WATCHER.name, Zone::Battlefield);
    let before = life(&game);
    roll(&mut game, roller);
    assert_eq!(life(&game), before);
    assert_eq!(rolled(&mut game), []);
    assert!(game.s.stack().is_empty());
}

/// Each player rolls in turn order, with the advantage of their own effects alone, and what follows
/// runs once, reading the highest result.
#[test]
fn a_group_of_players_continues_once() {
    let (mut game, roller) = game(EVERYONE.name, &[2, 1, 4]);
    game.give(game.them, ADVANTAGE.name, Zone::Battlefield);
    let before = life(&game);
    roll(&mut game, roller);
    assert_eq!(life(&game) - before, 7);
    assert_eq!(rolled(&mut game), [(6, 5), (6, 7)]);
}

/// All the players tied for the highest result have it, the roller's controller among them. The
/// players of one resolution are not those of the next.
#[test]
fn the_highest_rollers_are_all_who_tie_in_that_resolution() {
    let (mut game, roller) = game(TOP_ROLLERS.name, &[3, 3, 5, 2, 1, 6]);
    let lives = |game: &Game| {
        [game.me, game.them].map(|seat| vellum_kernel::Number::to_i64(game.s.player(seat).life()))
    };
    let mut expected = lives(&game);
    for lost in [[5, 5], [5, 0], [0, 5]] {
        roll(&mut game, roller);
        expected = [expected[0] - lost[0], expected[1] - lost[1]];
        assert_eq!(lives(&game), expected);
    }
}

/// Either result can go to the first instruction, and the second reads the one left, though the
/// first stops to ask and may do nothing. The dice are rolled once.
#[test]
fn the_result_left_is_read_whatever_the_first_instruction_did() {
    for (chosen, left) in [(5, 2), (2, 5)] {
        for (accept, gained) in [(Opt::Yes, i64::from(chosen)), (Opt::No, 0)] {
            let (mut game, roller) = game(ASSIGNER.name, &[2, 5]);
            let lives = |game: &Game| {
                [game.me, game.them]
                    .map(|seat| vellum_kernel::Number::to_i64(game.s.player(seat).life()))
            };
            let before = lives(&game);
            roll(&mut game, roller);
            let options: Vec<_> = game.current().candidates.options().collect();
            assert_eq!(options, [Opt::Number(2), Opt::Number(5)]);
            assert!(
                !game
                    .x
                    .events
                    .events()
                    .iter()
                    .any(|event| { matches!(event, Event::DiceAssigned { .. }) })
            );
            game.pick(Opt::Number(chosen));
            game.pick(accept);
            assert!(game.x.events.events().iter().any(|event| {
                matches!(event, Event::DiceAssigned { player, first, other }
                    if (*player, *first, *other) == (game.me, chosen, left))
            }));
            assert_eq!(
                lives(&game),
                [before[0] + gained, before[1] - i64::from(left)]
            );
            assert_eq!(rolled(&mut game), [(6, 2), (6, 5)]);
        }
    }
}

/// Ignoring a replacement die preserves both remaining rolls and their original order.
#[test]
fn an_ignored_die_does_not_reorder_the_retained_choices() {
    let (mut game, roller) = game(ASSIGNER.name, &[1, 3, 5]);
    game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
    roll(&mut game, roller);
    let options: Vec<_> = game.current().candidates.options().collect();
    assert_eq!(options, [Opt::Number(3), Opt::Number(5)]);
    game.pick(Opt::Number(5));
    game.pick(Opt::No);
    assert_eq!(rolled(&mut game), [(6, 3), (6, 5)]);
}

/// Two equal results leave nothing to choose.
#[test]
fn equal_results_are_assigned_without_a_question() {
    let (mut game, roller) = game(ASSIGNER.name, &[3, 3]);
    roll(&mut game, roller);
    assert_eq!(game.current().kind, DecisionKind::YesNo);
    game.pick(Opt::No);
    assert_eq!(rolled(&mut game), [(6, 3), (6, 3)]);
}

/// "{0}: The players roll dice, adding a bonus. If you rolled doubles, you gain 100 life. You gain
/// 1 life for each different result."
macro_rules! result_reader {
    ($name:literal, $players:expr, $count:literal, $sides:literal, $bonus:literal) => {
        card(
            $name,
            &[Face::EMPTY
                .cost(ManaCost::NONE)
                .types(Types::CREATURE)
                .power_toughness(1, 1)
                .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Choice(
                    ChoiceEffect::RollGroup(vellum_card::GroupRoll {
                        players: $players,
                        count: Amount::Fixed($count),
                        sides: $sides,
                        bonus: Amount::Fixed($bonus),
                        highest_only: false,
                        then: &[
                            if_then(Condition::RolledDoubles, &gain_life(you(), 100)),
                            Effect::GainLife {
                                player: you(),
                                amount: Amount::DistinctDieResults,
                            },
                        ],
                    }),
                ))])],
        )
    };
}

pub(super) static PAIR_READER: CardDef = result_reader!("Test Pair Reader", Players::You, 2, 8, 0);

pub(super) static MODIFIED_READER: CardDef =
    result_reader!("Test Modified Reader", Players::EachPlayer, 1, 6, 3);

/// CR 706.2: a result is what modifiers leave, which may be past the die's faces, and a die
/// ignored was never rolled (see CR 706.6).
#[test]
fn equal_and_different_results_are_read_of_the_final_results_retained() {
    for (roller_name, advantage, rolls, gained) in [
        (PAIR_READER.name, false, &[1, 1][..], 101),
        (PAIR_READER.name, false, &[2, 5], 2),
        (PAIR_READER.name, false, &[7, 7], 101),
        // The ignored 3 is neither a result of its own nor a match.
        (PAIR_READER.name, true, &[3, 7, 7], 101),
        (PAIR_READER.name, true, &[2, 2, 5], 2),
        // One die each, 7 and 7 after the bonus, then 7 and 8.
        (MODIFIED_READER.name, false, &[4, 4], 101),
        (MODIFIED_READER.name, false, &[4, 5], 2),
    ] {
        let (mut game, roller) = game(roller_name, rolls);
        if advantage {
            game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
        }
        let before = life(&game);
        roll(&mut game, roller);
        assert_eq!(life(&game) - before, gained, "{roller_name} {rolls:?}");
    }
}
