//! Who may ask for a creature attacking "that player" or the player with the most life.

use super::checked;
use crate::ability::Ability;
use crate::check::Malformed;
use crate::continuous::{Governed, LayerSpec, Modification, RuleChange, When};
use crate::effect::build::{draw, for_each_player, permanents, this, you};
use crate::effect::{Amount, Condition, Effect, Players};
use crate::filter::Filter;
use crate::target::{TargetKind, TargetSpec};
use crate::trigger::Trigger;

const THE_MOST_LIFE: Filter = Filter::AttackingPlayer(&Players::MostLife);

/// An instruction and the condition of an attack trigger find the player as they are read.
#[test]
fn an_instruction_and_an_attack_triggers_condition_name_the_player_attacked() {
    const EACH: &[Ability] =
        &[
            Ability::triggered(&Trigger::attack(Players::You)).effect(&for_each_player(
                Players::EachOpponent,
                &Effect::LoseLife {
                    player: Players::ThatPlayer,
                    amount: Amount::Count(&permanents(Filter::AttackingPlayer(
                        &Players::ThatPlayer,
                    ))),
                },
            )),
        ];
    const IF: &[Ability] = &[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Is(this(), THE_MOST_LIFE))
        .effect(&draw(you(), 1))];
    assert_eq!(checked(EACH), Ok(()));
    assert_eq!(checked(IF), Ok(()));
}

/// Nothing finds that player for a static ability, a target or a trigger about another event.
#[test]
fn no_other_reader_names_the_player_attacked() {
    const STATIC: &[Ability] = &[Ability::static_ability(&LayerSpec {
        affected: permanents(THE_MOST_LIFE),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })];
    const RULE: &[Ability] = &[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(permanents(THE_MOST_LIFE)),
        when: When::Never,
    })];
    const TARGET: &[Ability] =
        &[Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, THE_MOST_LIFE))];
    const ENTERS: &[Ability] = &[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Is(this(), THE_MOST_LIFE))
        .effect(&draw(you(), 1))];
    for refused in [STATIC, RULE, TARGET, ENTERS] {
        assert!(matches!(checked(refused), Err(Malformed::NotYet(_))));
    }
}
