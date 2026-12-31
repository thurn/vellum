//! A result its player pays to raise or lower once the die has landed ([CR 706.2a]), where the result
//! is below 0, and the one time a roll that waits for an answer is settled.
//!
//! [CR 706.2a]: https://yawgatog.com/resources/magic-rules/#R7062a

use vellum_card::prelude::*;

use super::{BELOW_ZERO, MINUS, game, life, roll, rolled, settle_triggers};
use crate::facade::{DecisionKind, Opt};

/// "After you roll a die, you may pay 2 life. If you do, increase or decrease the result by 1."
pub(super) static CHANGER: CardDef = card(
    "Test Roll Changer",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::replacing(&Replacement::adjusts_die(
            DieAdjustmentPayment::Life(2),
        ))])],
);

/// A natural 3 less 5 is -2, which is asked about as it stands, with what the instruction subtracts.
/// Lowered to -3, it is the one result that anything hears. Two life is paid once, however often the
/// paused resolution runs.
#[test]
fn a_result_below_zero_is_changed_once() {
    let (mut game, roller) = game(MINUS.name, &[3]);
    game.give(game.me, CHANGER.name, Zone::Battlefield);
    game.give(game.me, BELOW_ZERO.name, Zone::Battlefield);
    let before = life(&game);
    roll(&mut game, roller);
    let d = game.current();
    assert_eq!(d.prompt.purpose, Purpose::AdjustDie);
    assert_eq!(
        d.prompt.adjusts_die_for(),
        Some(DieAdjustmentPayment::Life(2))
    );
    // Results are raised by the most, so that -2 is the number 0.
    assert_eq!(d.prompt.most, 2);
    game.pick(Opt::Number(0));
    let d = game.current();
    assert_eq!(d.prompt.purpose, Purpose::DieDirection);
    assert_eq!(i32::from(d.prompt.count) - i32::from(d.prompt.most), -2);
    assert_eq!(life(&game), before);
    game.pick(Opt::Number(0));
    settle_triggers(&mut game);
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(rolled(&mut game), [(20, -3)]);
    // 2 paid, 1 for a result of 0 or less, and 100 less 3 from the watcher.
    assert_eq!(life(&game) - before, -2 + 1 + 97);
}
