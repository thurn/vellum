//! Dice that their player pays to roll again ([CR 706.2b]), in each kind of roll, and after another
//! player has one of them ignored ([CR 706.6]).
//!
//! [CR 706.2b]: https://yawgatog.com/resources/magic-rules/#R7062b
//! [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066

use vellum_card::prelude::*;

use super::{
    ADVANTAGE, ASSIGNER, EVERYONE, Game, HIGHEST, LAND, SEVERAL, SUMMED, game, life, roll, rolled,
    settle_triggers,
};
use crate::facade::card::ObjectAbility;
use crate::facade::{Choice, DecisionKind, Opt};

/// "Once each turn, you may pay {1} to reroll one or more dice you rolled."
pub(super) static REROLLER: CardDef = card(
    "Test Reroller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::replacing(
            &Replacement::rerolls_dice_once_each_turn(1),
        )])],
);

/// The ability of a sticker sheet, on an artifact: "{T}: The next time target player would roll one or
/// more dice this turn, instead they roll that many dice plus one, then you choose one of those rolls
/// to ignore."
pub(super) static SHEET: CardDef = card(
    "Test Sheet Ability",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::TAP]))
                .target(&TargetSpec::one(TargetKind::Player, Filter::Any))
                .effect(&replace_until(
                    &Replacement::extra_die_you_ignore(target_player()),
                    Duration::EndOfTurn,
                )),
        ])],
);

/// A game with `name` on the battlefield beside a permanent that rerolls and `lands` lands.
fn rerolling(name: &str, rolls: &[u8], lands: usize) -> (Game, crate::facade::ids::Slot) {
    let (mut game, roller) = game(name, rolls);
    game.give(game.me, REROLLER.name, Zone::Battlefield);
    for _ in 0..lands {
        game.give(game.me, LAND.name, Zone::Battlefield);
    }
    (game, roller)
}

/// The numbers offered to be rolled again, in order. The end comes first.
fn offered(game: &mut Game) -> Vec<i64> {
    let d = game.current();
    assert_eq!(d.prompt.purpose, Purpose::RerollDice);
    assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Done));
    (d.candidates.options())
        .filter_map(|o| match o {
            Opt::Number(n) => Some(vellum_kernel::Number::to_i64(n)),
            _ => None,
        })
        .collect()
}

fn results(game: &mut Game) -> Vec<i64> {
    rolled(game).into_iter().map(|(_, result)| result).collect()
}

/// The bonus of a group is added once to what the dice came up as last, and of dice of which all but
/// the highest are ignored only that one can be rolled again.
#[test]
fn a_group_adds_its_bonus_to_the_rerolled_dice() {
    for (name, rolls, asked, gained, events) in [
        (SUMMED.name, &[2, 5, 6][..], &[5, 2][..], 14, &[6, 5][..]),
        (HIGHEST.name, &[2, 5, 4, 2], &[5], 5, &[5]),
    ] {
        let (mut game, roller) = rerolling(name, rolls, 1);
        let before = life(&game);
        roll(&mut game, roller);
        assert_eq!(offered(&mut game), asked, "{name}");
        let lowest = *asked.last().unwrap();
        game.pick(Opt::Number(u8::try_from(lowest).unwrap()));
        if asked.len() > 1 {
            assert_eq!(offered(&mut game), [5]);
            game.pick(Opt::Done);
        }
        assert_eq!(life(&game) - before, gained, "{name}");
        assert_eq!(results(&mut game), events, "{name}");
    }
}

/// Each player of a group rolls for themselves, and a permanent rerolls only its controller's dice.
#[test]
fn only_the_player_who_rolled_rolls_again() {
    let (mut game, roller) = rerolling(EVERYONE.name, &[2, 6, 4], 1);
    let before = life(&game);
    roll(&mut game, roller);
    assert_eq!(game.current().player, game.me);
    assert_eq!(offered(&mut game), [2]);
    game.pick(Opt::Number(2));
    assert_eq!(results(&mut game), [7, 9]);
    assert_eq!(life(&game) - before, 9);
}

/// A pair in the order it was rolled keeps the place of the die that is rolled again.
#[test]
fn a_pair_keeps_its_places() {
    let (mut game, roller) = rerolling(ASSIGNER.name, &[1, 5, 3], 1);
    roll(&mut game, roller);
    assert_eq!(offered(&mut game), [1, 5]);
    game.pick(Opt::Number(1));
    game.pick(Opt::Done);
    let d = game.current();
    assert_eq!(d.prompt.purpose, Purpose::OneOf);
    let pair: Vec<Opt> = d.candidates.options().collect();
    assert_eq!(pair, [Opt::Number(3), Opt::Number(5)]);
}

/// Of forty dice, taking a number takes every die that shows it, so that one paused resolution can
/// remember the whole choice.
#[test]
fn many_dice_are_taken_by_the_number_they_show() {
    let mut rolls = vec![1; 30];
    rolls.extend([3; 10]);
    rolls.extend([2; 30]);
    let (mut game, roller) = rerolling(SEVERAL.name, &rolls, 1);
    let before = life(&game);
    roll(&mut game, roller);
    assert_eq!(offered(&mut game), [3, 1]);
    game.pick(Opt::Number(1));
    assert_eq!(offered(&mut game), [3]);
    game.pick(Opt::Done);
    // Whether to gain life for the ten odd results is asked, and for the thirty even ones is not.
    assert_eq!(game.current().kind, DecisionKind::YesNo);
    game.pick(Opt::Yes);
    assert_eq!(life(&game) - before, 40);
    let dice = results(&mut game);
    assert_eq!(dice.iter().filter(|&&n| n == 2).count(), 30);
    assert_eq!(dice.iter().filter(|&&n| n == 3).count(), 10);
}

/// Another player's sheet ability has them ignore one of two tied dice, and the player who rolled may
/// roll again only what they left. Nothing hears the die ignored or the attempt rolled again.
#[test]
fn another_player_ignores_a_tied_die_before_the_reroll() {
    let (mut game, roller) = rerolling(SUMMED.name, &[4, 4, 1, 6], 1);
    let sheet = game.give(game.them, SHEET.name, Zone::Battlefield);
    game.choose(Choice(0));
    game.pick(Opt::Activate {
        slot: sheet,
        ability: ObjectAbility::own(0),
    });
    game.pick(Opt::Player(game.me));
    game.pass_both();
    let before = life(&game);
    roll(&mut game, roller);
    let d = game.current();
    assert_eq!(
        (d.player, d.prompt.purpose),
        (game.them, Purpose::IgnoreDie)
    );
    assert_eq!(d.prompt.die_roller(), Some(game.me));
    // Two that show the same number are two options.
    let dice: Vec<Opt> = d.candidates.options().collect();
    assert_eq!(dice, [Opt::Number(4), Opt::Number(4), Opt::Number(1)]);
    game.pick(Opt::Number(4));
    assert_eq!(game.current().player, game.me);
    assert_eq!(offered(&mut game), [4, 1]);
    game.pick(Opt::Number(1));
    game.pick(Opt::Done);
    settle_triggers(&mut game);
    assert_eq!(results(&mut game), [6, 4]);
    assert_eq!(life(&game) - before, 13);
}

/// "{0}: Roll fourteen d20s. For each 20, you gain 1 life."
pub(super) static MANY_FACES: CardDef = card(
    "Test Many Faces Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::roll_dice(
            &Amount::Fixed(14),
            20,
            &[each_result(20, 20, &[gain_life(you(), 1)])],
        ))])],
);

/// A roll of many different numbers fills much of what a paused resolution can remember, and some of
/// its dice can still be rolled again.
#[test]
fn some_of_many_d20s_can_be_rolled_again() {
    let mut rolls: Vec<u8> = (1..=14).collect();
    rolls.push(20);
    let (mut game, roller) = rerolling(MANY_FACES.name, &rolls, 1);
    let before = life(&game);
    roll(&mut game, roller);
    assert_eq!(offered(&mut game).len(), 14);
    game.pick(Opt::Number(1));
    game.pick(Opt::Done);
    assert_eq!(life(&game) - before, 1);
}

/// A permanent whose player declined to use it is offered again once another has rolled dice again.
#[test]
fn a_declined_permanent_is_offered_for_the_new_results() {
    let (mut game, roller) = rerolling(SUMMED.name, &[1, 2, 3, 6], 2);
    let other = game.give(game.me, REROLLER.name, Zone::Battlefield);
    let before = life(&game);
    roll(&mut game, roller);
    assert_eq!(game.current().prompt.purpose, Purpose::DieModifier);
    game.pick(Opt::Object(other));
    assert_eq!(offered(&mut game), [2, 1]);
    game.pick(Opt::Done);
    // Only the first is left to ask about.
    assert_eq!(offered(&mut game), [2, 1]);
    game.pick(Opt::Number(1));
    game.pick(Opt::Done);
    assert_eq!(offered(&mut game), [3, 2]);
    game.pick(Opt::Number(2));
    game.pick(Opt::Done);
    assert_eq!(results(&mut game), [6, 3]);
    assert_eq!(life(&game) - before, 12);
}

/// CR 706.2b counts a reroll among the "effects that modify the result of a die roll". So rolling a die
/// again is no new roll to which an effect adds a die, and that effect has had its one opportunity
/// (see CR 614.5). Forge adds a die to the reroll too, and no ruling says which is meant.
#[test]
fn a_reroll_has_no_die_more() {
    let (mut game, roller) = rerolling(SUMMED.name, &[1, 2, 3, 5, 6], 1);
    game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
    let before = life(&game);
    roll(&mut game, roller);
    assert_eq!(offered(&mut game), [3, 2]);
    game.pick(Opt::Number(2));
    game.pick(Opt::Done);
    assert_eq!(results(&mut game), [5, 3]);
    assert_eq!(life(&game) - before, 11);
}
