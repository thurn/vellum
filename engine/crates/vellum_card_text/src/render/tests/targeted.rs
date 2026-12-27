//! "Whenever you become the target", alone and joined to a permanent's event. Also a target that
//! shares a card type with an earlier one.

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

/// An opponent's permanent is never "another" than one of yours, and two permanents of one kind
/// are named together.
#[test]
fn a_target_that_shares_a_card_type_with_an_earlier_one() {
    static YOURS_AND_THEIRS: CardDef = one_face(
        "Test Trade",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell()
                .targeting(&[
                    TargetSpec::permanent(Filter::All(&[nonland(), yours()])),
                    TargetSpec::permanent(Filter::Whose(&Players::EachOpponent))
                        .sharing_card_type_with(0),
                ])
                .effect(&may(you(), &exchange_control(target(), nth_target(1))))])],
    );
    static ANY_TWO: CardDef = one_face(
        "Test Swap",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell()
                .targeting(&[
                    TargetSpec::permanent(nonland()),
                    TargetSpec::permanent(nonland()).sharing_card_type_with(0),
                ])
                .effect(&exchange_control(target(), nth_target(1)))])],
    );
    assert_eq!(
        render(&YOURS_AND_THEIRS),
        "You may exchange control of target nonland permanent you control and target permanent an \
         opponent controls that shares a card type with it."
    );
    assert_eq!(
        render(&ANY_TWO),
        "Exchange control of two target nonland permanents that share a card type."
    );
}
