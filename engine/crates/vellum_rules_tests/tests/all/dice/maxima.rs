//! "Whenever you roll a die's highest natural result" ([`Trigger::natural_maximum`]): the face the
//! die shows before anything is added to it or subtracted from it ([CR 706.2]), once for each die
//! kept ([CR 603.2c]), and never for one ignored ([CR 706.6]).
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
//! [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066

use vellum_card::prelude::*;

use super::groups::{HIGHEST, SUMMED};
use super::{ADVANTAGE, AMOUNT, MINUS, game, life, roll, settle_triggers};

/// "Whenever you roll a die's highest natural result, you gain 50 life."
pub(super) static MAXIMA: CardDef = card(
    "Test Maximum Watcher",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(
            &[Ability::triggered(&Trigger::natural_maximum(Players::You))
                .effect(&gain_life(you(), 50))],
        )],
);

/// How many of the watchers' triggers a roll of `roller` makes with `watchers` in play. The rollers
/// themselves gain less than 50 life.
fn heard(roller: &str, rolls: &[u8], advantage: bool, watchers: usize) -> i64 {
    let (mut game, roller) = game(roller, rolls);
    for _ in 0..watchers {
        game.give(game.me, MAXIMA.name, Zone::Battlefield);
    }
    if advantage {
        game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
    }
    let before = life(&game);
    roll(&mut game, roller);
    settle_triggers(&mut game);
    (life(&game) - before) / 50
}

#[test]
fn a_natural_maximum_is_the_die_before_its_modifiers() {
    for (roller, rolls, times) in [
        (AMOUNT.name, &[20][..], 1),
        (AMOUNT.name, &[19], 0),
        // 20 - 5 is 15, from a die that showed 20.
        (MINUS.name, &[20], 1),
        // 3 + 3 is 6, from a six-sided die that showed 3.
        (HIGHEST.name, &[3, 1, 2], 0),
        (HIGHEST.name, &[6, 1, 2], 1),
    ] {
        assert_eq!(heard(roller, rolls, false, 1), times, "{roller} {rolls:?}");
    }
}

#[test]
fn each_die_kept_at_its_highest_face_triggers_once() {
    for (roller, rolls, advantage, times) in [
        (SUMMED.name, &[6, 6][..], false, 2),
        (SUMMED.name, &[6, 5], false, 1),
        (SUMMED.name, &[5, 5], false, 0),
        // The third 6 is the die ignored.
        (SUMMED.name, &[6, 6, 6], true, 2),
        // Of equal rolls, all but one are ignored.
        (HIGHEST.name, &[6, 6, 6], false, 1),
        (AMOUNT.name, &[20, 20], true, 1),
    ] {
        assert_eq!(
            heard(roller, rolls, advantage, 1),
            times,
            "{roller} {rolls:?}"
        );
    }
    assert_eq!(heard(SUMMED.name, &[6, 6], false, 2), 4, "two watchers");
}

#[test]
fn an_opponents_die_is_not_heard() {
    let (mut game, roller) = game(AMOUNT.name, &[20]);
    game.give(game.them, MAXIMA.name, Zone::Battlefield);
    let (me, them) = (game.me, game.them);
    let before = [me, them].map(|p| vellum_kernel::Number::to_i64(game.s.player(p).life()));
    roll(&mut game, roller);
    settle_triggers(&mut game);
    let after = [me, them].map(|p| vellum_kernel::Number::to_i64(game.s.player(p).life()));
    assert_eq!(after, [before[0] + 20, before[1]]);
}
