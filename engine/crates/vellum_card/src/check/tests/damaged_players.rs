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
    const PERMANENTS: Trigger =
        Trigger::is_dealt_damage_by_each_source(crate::Subject::A(Filter::Any), false).batched();
    const PERMANENTS_DRAW: &[Ability] =
        &[Ability::triggered(&PERMANENTS).effect(&draw(Players::You, 1))];
    let with = |trigger: &'static Trigger, effect: &'static Effect| {
        checked(Box::leak(Box::new([
            Ability::triggered(trigger).effect(effect)
        ])))
    };
    assert_eq!(checked(DRAWS), Ok(()));
    assert_eq!(checked(PERMANENTS_DRAW), Err(Malformed::BatchedTrigger));
    for (effect, refused) in [
        (&THAT_PLAYER, Malformed::ThatPlayer),
        (&THAT_MUCH, Malformed::Carried),
    ] {
        assert_eq!(with(&EACH, effect), Ok(()));
        assert_eq!(with(&TOGETHER, effect), Err(refused));
    }
}

/// "Whenever one or more creatures deal damage to a player" triggers once for each player (CR
/// 603.2c), who is "that player", but has neither one source for "it" nor one amount for "that
/// much".
#[test]
fn one_or_more_sources_of_damage_are_no_one_source_and_no_one_amount() {
    const EACH: Trigger =
        Trigger::deals_damage_to(crate::Subject::A(Filter::Any), Players::EachPlayer, false);
    const TOGETHER: Trigger = EACH.batched();
    static THAT_PLAYER: Effect = draw(Players::ThatPlayer, 1);
    static THAT_MUCH: Effect = Effect::GainLife {
        player: Players::You,
        amount: Amount::Carried,
    };
    static THAT_SOURCE: Effect = Effect::Tap(Objects::TriggeredOn);
    let with = |trigger: &'static Trigger, effect: &'static Effect| {
        checked(Box::leak(Box::new([
            Ability::triggered(trigger).effect(effect)
        ])))
    };
    assert_eq!(with(&TOGETHER, &THAT_PLAYER), Ok(()));
    for (effect, refused) in [
        (&THAT_MUCH, Malformed::Carried),
        (&THAT_SOURCE, Malformed::TriggeredOn),
    ] {
        assert_eq!(with(&EACH, effect), Ok(()));
        assert_eq!(with(&TOGETHER, effect), Err(refused));
    }
}
