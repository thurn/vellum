//! "[Do this] or [do that]" ([`Effect::OneOf`]): how many instructions it chooses among, and how
//! many such choices an ability has.

use super::{Checked, Malformed};
use crate::ability::{Ability, Behavior};
use crate::definition::CardDef;
use crate::effect::{Branches, ChoiceEffect, Effect};

/// An ability has at most one [`Effect::OneOf`], of two or more instructions
/// ([`Malformed::OneOf`]), or one [`ChoiceEffect::ModifyOneOf`] or
/// [`ChoiceEffect::ReturnEitherFace`], [`ChoiceEffect::Vote`], [`ChoiceEffect::SecretVote`],
/// [`ChoiceEffect::CollectOptions`], [`ChoiceEffect::SecretBinary`] or
/// [`ChoiceEffect::SecretNumbers`] in its place: the prompt finds what it names in the ability
/// ([`Ability::one_of`], [`Ability::modify_one_of`], [`Ability::returned_either_face`],
/// [`Ability::vote_options`], [`Ability::collected_options`], [`Ability::word_options`],
/// [`Ability::chooses_secret_numbers`]).
pub(super) const fn card(def: &CardDef) -> Checked {
    let mut f = 0;
    while f < def.faces.len() {
        let abilities = def.faces[f].abilities;
        let mut i = 0;
        while i < abilities.len() {
            let choices = match abilities[i].body() {
                Behavior::Data(effect) => in_effect(effect),
                Behavior::Custom(_) => 0,
            } + in_modes(&abilities[i]);
            if choices > 1 {
                return Err(Malformed::OneOf);
            }
            i += 1;
        }
        f += 1;
    }
    Ok(())
}

const fn in_modes(ability: &Ability) -> usize {
    let Some(modal) = ability.modes() else {
        return 0;
    };
    let mut choices = match modal.shared {
        Some(shared) => in_effect(shared),
        None => 0,
    };
    let mut i = 0;
    while i < modal.modes.len() {
        choices += in_effect(modal.modes[i].effect);
        i += 1;
    }
    choices
}

/// How many [`Effect::OneOf`]s `effect` has. One of fewer than two instructions counts as two,
/// which no ability may have.
const fn in_effect(effect: &Effect) -> usize {
    if let Effect::Choice(
        ChoiceEffect::ModifyOneOf { .. }
        | ChoiceEffect::ReturnEitherFace(_)
        | ChoiceEffect::SecretNumbers { .. },
    ) = effect
    {
        return 1;
    }
    match effect.branches() {
        Branches::Within(then) if effect.votes_among().is_some() => 1 + in_effect(then),
        Branches::OneOf(effects) => {
            let own = if effects.len() < 2 { 2 } else { 1 };
            own + in_effects(effects)
        }
        Branches::Sequence(effects) => {
            let own = matches!(effect, Effect::Choice(ChoiceEffect::CollectOptions { .. }));
            own as usize + in_effects(effects)
        }
        Branches::If {
            then, otherwise, ..
        } => {
            in_effect(then)
                + match otherwise {
                    Some(otherwise) => in_effect(otherwise),
                    None => 0,
                }
        }
        Branches::FirstWilling(accept, decline) => in_effect(accept) + in_effect(decline),
        Branches::May(effect)
        | Branches::Unless(effect, _)
        | Branches::ForEachPlayer(effect)
        | Branches::ForEachObject(effect)
        | Branches::Within(effect) => in_effect(effect),
        Branches::Repeat { body, action, .. } => {
            in_effect(body)
                + match action {
                    Some(action) => in_effect(action),
                    None => 0,
                }
        }
        Branches::Table(zero_or_less, rows) => {
            let mut choices = in_effects(zero_or_less);
            let mut row = 0;
            while row < rows.len() {
                choices += in_effects(rows[row].effect);
                row += 1;
            }
            choices
        }
        Branches::Flips([won, lost, all]) => {
            let own = matches!(
                effect,
                Effect::Choice(
                    ChoiceEffect::SecretBinary { .. }
                        | ChoiceEffect::Joint(crate::JointChoice::SplitOpponents { .. })
                )
            );
            own as usize + in_effect(won) + in_effect(lost) + in_effect(all)
        }
        Branches::Single => 0,
    }
}

const fn in_effects(effects: &[Effect]) -> usize {
    let mut choices = 0;
    let mut i = 0;
    while i < effects.len() {
        choices += in_effect(&effects[i]);
        i += 1;
    }
    choices
}
