//! "Whenever one or more opponents are dealt damage" ([`Trigger::player_dealt`], batched).

use super::*;
use crate::{Dealing, Trigger};

/// It triggers once for all the players dealt damage together (CR 603.2c), so it has neither one
/// player for "that player" nor one amount for "that much", and only players may be the "one or
/// more".
#[test]
fn one_or_more_damaged_players_are_no_one_player_and_no_one_amount() {
    const EACH: Trigger = Trigger::player_dealt(Players::EachOpponent, Dealing::Any);
    const TOGETHER: Trigger = EACH.batched();
    const DRAWS: &[Ability] = &[Ability::triggered(&TOGETHER).effect(&draw(Players::You, 1))];
    static THAT_PLAYER: Effect = draw(Players::ThatPlayer, 1);
    static THAT_MUCH: Effect = Effect::GainLife {
        player: Players::You,
        amount: Amount::Carried,
    };
    const BY_SOURCE: Trigger =
        Trigger::deals_damage_to(crate::Subject::A(Filter::Any), Players::You, false).batched();
    const BY_SOURCE_DRAWS: &[Ability] =
        &[Ability::triggered(&BY_SOURCE).effect(&draw(Players::You, 1))];
    let with = |trigger: &'static Trigger, effect: &'static Effect| {
        checked(Box::leak(Box::new([
            Ability::triggered(trigger).effect(effect)
        ])))
    };
    assert_eq!(checked(DRAWS), Ok(()));
    assert_eq!(checked(BY_SOURCE_DRAWS), Err(Malformed::BatchedTrigger));
    for (effect, refused) in [
        (&THAT_PLAYER, Malformed::ThatPlayer),
        (&THAT_MUCH, Malformed::Carried),
    ] {
        assert_eq!(with(&EACH, effect), Ok(()));
        assert_eq!(with(&TOGETHER, effect), Err(refused));
    }
}
