//! "Whenever you become the target", alone and joined to a permanent's event.

use super::{one_face, render};
use crate::prelude::*;
use crate::trigger::{Subject, TriggerEvent};

#[test]
fn you_and_another_permanent_share_one_whenever() {
    static ALONE: CardDef = one_face(
        "Test Safekeeping",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::triggered(
                &Trigger::YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY.whose(Players::EachOpponent),
            )
            .effect(&draw(you(), 1))])],
    );
    static BOTH: CardDef = one_face(
        "Test Shield",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::triggered(
                &Trigger::YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY
                    .whose(Players::EachOpponent)
                    .also(
                        &const {
                            Trigger::of(
                                TriggerEvent::BecomesTargetOfSpellOrAbility,
                                Subject::Another(Filter::Whose(&Players::You)),
                            )
                            .whose(Players::EachOpponent)
                        },
                    ),
            )
            .effect(&draw(you(), 1))])],
    );
    assert_eq!(
        render(&ALONE),
        "Whenever you become the target of a spell or ability an opponent controls, draw a card."
    );
    assert_eq!(
        render(&BOTH),
        "Whenever you or another permanent you control becomes the target of a spell or ability \
         an opponent controls, draw a card."
    );
}
