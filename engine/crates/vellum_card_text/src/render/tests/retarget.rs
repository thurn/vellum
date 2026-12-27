//! The three ways a spell or ability's targets change ([`TargetChange`]), and the target
//! "spell or ability" with and without "with a single target", against their Oracle text.

use crate::effect::build::{exchange_control, if_then, if_you_do, may, sequence, target, you};
use crate::prelude::{
    Ability, Cost, Effect, Filter, Objects, Players, StackEffect, TargetChange, TargetSpec, Trigger,
};
use crate::render::render_ability;

const fn change(how: TargetChange) -> Effect {
    Effect::OnStack(StackEffect::ChangeTargets { of: target(), how })
}

#[test]
fn change_the_target_renders_with_a_single_target() {
    static CHANGE: Effect = change(TargetChange::ChangeTheTarget);
    assert_eq!(
        render_ability(
            &Ability::spell()
                .target(&const { TargetSpec::spell().with_a_single_target() })
                .effect(&CHANGE)
        ),
        "Change the target of target spell with a single target."
    );
    assert_eq!(
        render_ability(
            &Ability::spell()
                .target(&const { TargetSpec::spell_or_ability().with_a_single_target() })
                .effect(&CHANGE)
        ),
        "Change the target of target spell or ability with a single target."
    );
}

#[test]
fn choose_new_targets_renders_as_a_choice() {
    static CHOOSE: Effect = change(TargetChange::ChooseNew);
    assert_eq!(
        render_ability(
            &Ability::spell()
                .target(&const { TargetSpec::spell() })
                .effect(&CHOOSE)
        ),
        "You may choose new targets for target spell."
    );
}

#[test]
fn change_one_to_renders_its_new_target() {
    static TO_THIS: Effect = change(TargetChange::ChangeOneTo(Objects::This));
    assert_eq!(
        render_ability(
            &Ability::activated(Cost::NONE)
                .target(&const { TargetSpec::spell_or_ability() })
                .effect(&TO_THIS)
        ),
        "{0}: Change a target of target spell or ability to this permanent."
    );
}

/// Perplexing Chimera: "you" exchange control yourself, so nothing is had done.
#[test]
fn an_exchange_for_a_spell_renders_with_its_new_targets() {
    static EXCHANGE: Effect = exchange_control(Objects::This, Objects::TriggeredOn);
    static CHOOSE: Effect = Effect::OnStack(StackEffect::ChangeTargets {
        of: Objects::TriggeredOn,
        how: TargetChange::ChooseNew,
    });
    static BOTH: Effect = sequence(&[may(you(), &EXCHANGE), if_then(if_you_do(), &CHOOSE)]);
    assert_eq!(
        render_ability(
            &Ability::triggered(&const { Trigger::casts(Players::EachOpponent, Filter::Any) })
                .effect(&BOTH)
        ),
        "Whenever an opponent casts a spell, you may exchange control of this permanent and that \
         spell. If you do, you may choose new targets for the spell."
    );
}

/// Captured by the Consulate: once the condition has asked for a single target, "the target" is it.
#[test]
fn a_single_target_asked_for_is_the_one_changed() {
    use crate::{Condition, Filter, Players, Trigger};
    static CAST: Trigger = Trigger::casts(Players::EachOpponent, Filter::Any);
    static SINGLE: Condition = Condition::HasSingleTarget(Objects::TriggeredOn);
    static SEVERAL: Condition = Condition::Not(&SINGLE);
    static CHANGE: Effect = Effect::OnStack(StackEffect::ChangeTargets {
        of: Objects::TriggeredOn,
        how: TargetChange::ChangeOneTo(Objects::This),
    });
    assert_eq!(
        render_ability(&Ability::triggered(&CAST).only_if(&SINGLE).effect(&CHANGE)),
        "Whenever an opponent casts a spell, if it has a single target, change the target to this \
         permanent if able."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&CAST).only_if(&SEVERAL).effect(&CHANGE)),
        "Whenever an opponent casts a spell, if it doesn't have a single target, change a target \
         of that spell to this permanent."
    );
}

/// Unbound Flourishing: a spell's X doubled, and one ability about a spell or an ability whose
/// cost contains {X}.
#[test]
fn a_doubled_x_and_a_cost_that_contains_x() {
    use crate::effect::build::{copy_spell, double_x};
    use crate::prelude::instant_or_sorcery;
    use crate::{Condition, Players, Trigger};
    static CAST: Trigger = Trigger::casts(Players::You, crate::Filter::ManaCostHasX);
    static ACTIVATES: Trigger = Trigger::activates(Players::You);
    static EITHER: Trigger = Trigger::casts(Players::You, instant_or_sorcery()).also(&ACTIVATES);
    static DOUBLE: Effect = double_x(Objects::TriggeredOn);
    static COPY: Effect = copy_spell(Objects::TriggeredOn);
    assert_eq!(
        crate::render::render_ability(&Ability::triggered(&CAST).effect(&DOUBLE)),
        "Whenever you cast a spell with {X} in its mana cost, double the value of X."
    );
    assert_eq!(
        crate::render::render_ability(
            &Ability::triggered(&EITHER)
                .only_if(&Condition::ActivationCostHasX)
                .effect(&COPY)
        ),
        "Whenever you cast an instant or sorcery spell or activate an ability that isn't a mana \
         ability, if that spell's mana cost or that ability's activation cost contains {X}, copy \
         that spell or ability. You may choose new targets for the copy."
    );
}

/// Psychic Rebuttal: the ability word begins the sentence about the copy, not the last one.
#[test]
fn a_countered_spell_that_may_be_copied() {
    use crate::Condition;
    use crate::effect::build::{counter_then_may_copy, target};
    static KICKED: Condition = Condition::Paid(crate::CastingKind::Kicker);
    assert_eq!(
        render_ability(
            &Ability::spell()
                .target(&const { TargetSpec::spell() })
                .effect(&const { counter_then_may_copy(target(), &KICKED) })
        ),
        "Counter target spell. If this spell was kicked, you may copy the spell countered this \
         way. You may choose new targets for the copy."
    );
}
