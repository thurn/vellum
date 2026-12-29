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

/// The cost is all three permanents or nothing, so it is one payment.
#[test]
fn a_penalty_for_not_returning_several_is_said_with_unless() {
    use crate::{Cost, CostPart};
    static OVINOMANCER: Ability = when_enters(&sequence(&[
        crate::prelude::may_pay_cost(
            you(),
            Cost::of_parts(&[CostPart::return_n_to_hand(
                Filter::Types(crate::prelude::Types::LAND),
                3,
            )]),
        ),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]));
    let text = render_ability(&OVINOMANCER);
    assert!(
        text.contains("unless you return three lands you control to their owner's hand"),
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
                    what: Governed::Attack(target()),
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

#[test]
fn discarding_any_number_then_drawing_keeps_the_draw_in_the_same_instruction() {
    use crate::prelude::{Amount, Effect, hand_of};

    static EFFECT: Effect = sequence(&[
        Effect::DiscardUpTo {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        Effect::Draw {
            player: Players::You,
            count: Amount::ThatMany,
        },
    ]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&EFFECT)),
        "Discard any number of cards, then draw that many cards."
    );
}

#[test]
fn counting_cards_after_milling_names_the_mill() {
    use crate::prelude::{Amount, Effect, Types, mill};

    static EFFECT: Effect = sequence(&[
        mill(you(), 2),
        Effect::GainLife {
            player: Players::You,
            amount: Amount::Count(&Objects::Matching(
                &Objects::Those,
                Filter::Types(Types::LAND),
            )),
        },
    ]);
    let text = render_ability(&Ability::spell().effect(&EFFECT));
    assert!(
        text.contains("for each land card milled this way"),
        "{text}"
    );
}

#[test]
fn the_owner_of_a_spell_or_permanent_chooses_where_it_goes_in_the_library() {
    use crate::prelude::{Colors, Effect, LibraryPosition, TargetKind, put_into_library};

    static TARGET: TargetSpec = TargetSpec::one(
        TargetKind::SpellOrPermanent,
        Filter::Colors(Colors::BLUE.union(Colors::GREEN)),
    );
    static EFFECT: Effect = put_into_library(target(), LibraryPosition::TopOrBottom);
    let text = render_ability(&Ability::spell().target(&TARGET).effect(&EFFECT));
    assert_eq!(
        text,
        "Choose target spell or permanent that's blue or green. Its owner puts it on their \
         choice of the top or bottom of their library."
    );
}

#[test]
fn the_next_turn_duration_applies_to_the_size_and_keyword_changes() {
    use crate::prelude::{Cost, Effect, Keywords, Modification, modify};

    static EFFECT: Effect = modify(
        target(),
        &[
            Modification::ModifyPt(-1, 0),
            Modification::LoseKeywords(Keywords::HASTE),
        ],
        Duration::UntilYourNextTurn,
    );
    static TARGET: TargetSpec = TargetSpec::creature();
    let ability = Ability::activated(Cost::loyalty(1))
        .target(&TARGET)
        .effect(&EFFECT);
    assert_eq!(
        render_ability(&ability),
        "+1: Target creature gets -1/-0 and loses haste until your next turn."
    );
    assert_eq!(
        crate::render::render_worded(&ability, crate::Wording::of(0).with_duration_first()),
        "+1: Until your next turn, target creature gets -1/-0 and loses haste."
    );
}
