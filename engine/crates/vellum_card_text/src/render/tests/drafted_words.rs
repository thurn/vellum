//! Wordings of conditions and durations that Phase drafts use, against the Oracle text of
//! Coral Atoll, Alchemist's Vial, Imps' Taunt and Mahadi, Emporium Master.

use crate::prelude::{
    Ability, Condition, Duration, Filter, Governed, Objects, Place, Players, Prompt, Purpose,
    RuleChange, TargetSpec, When, change_rule, if_then, may_choose, permanents, return_to_hand,
    sacrifice, sequence, target, this, those, when_enters, you,
};
use crate::render::render_ability;

#[test]
fn a_penalty_for_returning_nothing_is_said_with_unless() {
    static LAND: Objects = permanents(Filter::Types(crate::prelude::Types::LAND));
    static ATOLL: Ability = when_enters(&sequence(&[
        may_choose(
            you(),
            LAND,
            Prompt::new(Purpose::ReturnToHandCost)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]));
    let text = render_ability(&ATOLL);
    assert!(
        text.contains("sacrifice it unless you return a land to its owner's hand"),
        "{text}"
    );
}

#[test]
fn two_bans_on_one_target_are_said_together() {
    static VIAL: Ability = Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Attack {
                        attackers: target(),
                        unless_defender_controls: None,
                    },
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]));
    assert_eq!(
        render_ability(&VIAL),
        "Target creature can't attack or block this turn."
    );
}

#[test]
fn a_requirement_for_the_turn_says_this_turn() {
    static TAUNT: Ability = Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustAttack(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ));
    assert_eq!(
        render_ability(&TAUNT),
        "Target creature attacks this turn if able."
    );
}
