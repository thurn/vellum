//! The defending player in the condition of a creature's own static ability, and in triggers on
//! any creature's attack.

use crate::render::render_ability;
use crate::{
    Ability, Amount, Comparison, Condition, Filter, Governed, Objects, Players, RuleChange,
    Subject, TargetKind, TargetSpec, Trigger, TriggerEvent, Types, When,
};
use vellum_card::effect::build::{
    destroy, lose_life, permanents, permanents_controlled_by, target,
};

static CANT_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack(Objects::This),
    when: When::Never,
};
static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(Objects::This),
    when: When::AsUsual,
};
static ARTIFACTS: Objects =
    permanents_controlled_by(&Players::DefendingPlayer, Filter::Types(Types::ARTIFACT));
static AN_ARTIFACT: Condition = Condition::Compare(
    Amount::Count(&ARTIFACTS),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

#[test]
fn a_creatures_own_attack_asks_what_the_defending_player_controls() {
    static IF: Ability = Ability::rule_change(&CANT_ATTACK).only_if(&AN_ARTIFACT);
    static UNLESS: Ability =
        Ability::rule_change(&CANT_ATTACK).only_if(&Condition::Not(&AN_ARTIFACT));
    static WHILE: Ability = Ability::rule_change(&UNBLOCKABLE).only_if(&AN_ARTIFACT);
    static THREE: Ability = Ability::rule_change(&UNBLOCKABLE).only_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::DefendingPlayer),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(3),
    ));
    for (ability, text) in [
        (
            &IF,
            "This permanent can't attack if defending player controls an artifact.",
        ),
        (
            &UNLESS,
            "This permanent can't attack unless defending player controls an artifact.",
        ),
        (
            &WHILE,
            "As long as defending player controls an artifact, this permanent can't be blocked.",
        ),
        (
            &THREE,
            "As long as defending player controls three or more artifacts, this permanent can't be blocked.",
        ),
    ] {
        assert_eq!(render_ability(ability), text);
    }
}

#[test]
fn a_creature_attacks_alone_and_attacks_a_player_unblocked() {
    static ONLY_ALONE: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::OnlyAttacksAlone(Objects::This),
        when: When::AsUsual,
    };
    static LOSES: Ability = Ability::triggered(&Trigger::ATTACKS_A_PLAYER_AND_ISNT_BLOCKED)
        .effect(&lose_life(Players::ThatPlayer, 2));
    assert_eq!(
        render_ability(&Ability::rule_change(&ONLY_ALONE)),
        "This permanent can only attack alone."
    );
    assert_eq!(
        render_ability(&LOSES),
        "Whenever this permanent attacks a player and isn't blocked, that player loses 2 life."
    );
}

#[test]
fn a_target_of_an_attack_trigger_is_one_defending_player_controls() {
    static ARTIFACT: TargetSpec =
        TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
            .that_player_controls();
    static UNBLOCKED: Ability = Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .target(&ARTIFACT)
        .effect(&destroy(target()));
    static ANOTHERS: Ability = Ability::triggered(
        const {
            &Trigger::of(
                TriggerEvent::Attacks,
                Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            )
        },
    )
    .target(&ARTIFACT)
    .effect(&destroy(target()));
    assert_eq!(
        render_ability(&UNBLOCKED),
        "Whenever this permanent attacks and isn't blocked, destroy target artifact defending player controls."
    );
    assert_eq!(
        render_ability(&ANOTHERS),
        "Whenever a creature you control attacks, destroy target artifact defending player controls."
    );
}

#[test]
fn the_defending_player_is_that_player_after_the_condition_names_them() {
    static TRIGGERED: Ability = Ability::triggered(&Trigger::ATTACKS)
        .only_if(&AN_ARTIFACT)
        .effect(&vellum_card::effect::build::destroy(ARTIFACTS));
    let text = render_ability(&TRIGGERED);
    assert!(
        text.contains("if defending player controls an artifact")
            && text.contains("that player controls"),
        "{text}"
    );
}

#[test]
fn a_condition_asks_whether_you_are_the_defending_player() {
    static YOU: Condition = Condition::IsPlayer(Players::You, Players::DefendingPlayer);
    static ATTACKED: Trigger = Trigger::of(
        TriggerEvent::Attacks,
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
    );
    static IF: Ability = Ability::triggered(&ATTACKED)
        .only_if(&YOU)
        .effect(&lose_life(Players::You, 1));
    static IF_NOT: Ability = Ability::triggered(&ATTACKED)
        .only_if(&Condition::Not(&YOU))
        .effect(&lose_life(Players::You, 1));
    for (ability, said) in [
        (&IF, "if you're the defending player"),
        (&IF_NOT, "if you aren't the defending player"),
    ] {
        assert_eq!(
            render_ability(ability),
            format!("Whenever a creature an opponent controls attacks, {said}, you lose 1 life.")
        );
    }
}
