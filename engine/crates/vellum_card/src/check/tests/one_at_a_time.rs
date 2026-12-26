//! Players who discard or sacrifice "of their choice" choose before anything moves.

use super::*;
use crate::Amount;
use crate::effect::build::{hand_of, sacrifice_chosen};

const HALF_THEIR_HAND: Amount = Amount::Half {
    of: &Amount::Count(&hand_of(&Players::ThatPlayer)),
    round_up: true,
};

const fn half_a_hand(player: Players) -> Effect {
    Effect::Discard {
        player,
        count: HALF_THEIR_HAND,
    }
}

#[test]
fn a_group_discards_and_sacrifices_together_and_not_one_player_at_a_time() {
    const EACH_HALF: &[Ability] = &[Ability::spell().effect(&for_each_player(
        Players::EachPlayer,
        &half_a_hand(that_player()),
    ))];
    const EACH_ONE: &[Ability] = &[Ability::spell().target(&A_PLAYER).effect(&for_each_player(
        Players::Target(SpecIx::new(0)),
        &discard(that_player(), 1),
    ))];
    const EACH_SACRIFICES: &[Ability] = &[Ability::spell().effect(&for_each_player(
        Players::EachOpponent,
        &sacrifice_chosen(that_player(), Filter::Any, 1),
    ))];
    const TOGETHER: &[Ability] = &[Ability::spell().effect(&half_a_hand(Players::EachPlayer))];
    for one_at_a_time in [EACH_HALF, EACH_ONE, EACH_SACRIFICES] {
        assert_eq!(checked(one_at_a_time), Err(Malformed::OneAtATime));
    }
    assert_eq!(checked(TOGETHER), Ok(()));
}

/// "That player" is each of a group in the count, and nobody where one player discards.
#[test]
fn only_a_group_counts_for_each_player_apart() {
    const YOU: &[Ability] = &[Ability::spell().effect(&half_a_hand(Players::You))];
    assert_eq!(checked(YOU), Err(Malformed::ThatPlayer));
}
