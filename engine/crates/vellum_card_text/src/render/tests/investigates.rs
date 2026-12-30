//! "Investigate" beside "create a Clue token", which some Oracle texts say for the same action.

use crate::definition::{CardDef, Face, card};
use crate::prelude::{
    Ability, Amount, Duration, Effect, Filter, Modification, Players, Subtype, TargetSpec, Types,
    create_tokens, draw, may, modify, permanents, sequence, target, when_enters, you,
};
use crate::render::render_ability;
use crate::{
    Comparison, Condition, Dealing, KeywordEffect, Span, Subject, Tally, Trigger, TurnStep,
};

static CLUE: CardDef = card(
    "Clue Token",
    &[Face {
        types: Types::ARTIFACT,
        subtypes: crate::SubtypeWords::new(crate::Subtypes::of(&[Subtype::Clue])),
        ..Face::EMPTY
    }],
);

const fn investigates(player: Players, count: u8) -> KeywordEffect {
    KeywordEffect::Investigate {
        player,
        count,
        token: &CLUE,
    }
}

static ONCE: KeywordEffect = investigates(Players::You, 1);

/// Novice Inspector says "investigate" and Messenger Hawk "create a Clue token".
#[test]
fn investigating_and_creating_a_clue_keep_their_own_words() {
    static INVESTIGATE: Effect = Effect::Keyword(&ONCE);
    static CREATE: Effect = create_tokens(you(), &CLUE, 1);
    assert_eq!(
        render_ability(&when_enters(&INVESTIGATE)),
        "When this permanent enters, investigate."
    );
    assert_eq!(
        render_ability(&when_enters(&CREATE)),
        "When this permanent enters, create a Clue token."
    );
}

/// An optional investigation, and one that another instruction follows.
#[test]
fn investigate_is_a_verb_of_its_player() {
    static MAY: Effect = may(you(), &Effect::Keyword(&ONCE));
    static THEN_DRAW: Effect = sequence(&[Effect::Keyword(&ONCE), draw(you(), 1)]);
    assert_eq!(
        render_ability(&when_enters(&MAY)),
        "When this permanent enters, you may investigate."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&THEN_DRAW)),
        "Investigate. Draw a card."
    );
}

/// Ezrim, Agency Chief's "investigate twice", Confirm Suspicions' "investigate three times", and
/// the third person of another player's investigation, as Declaration in Stone has.
#[test]
fn investigate_says_who_and_how_often() {
    static TWICE: KeywordEffect = investigates(Players::You, 2);
    static THRICE: KeywordEffect = investigates(Players::You, 3);
    static EACH: KeywordEffect = investigates(Players::EachPlayer, 1);
    for (effect, text) in [
        (&TWICE, "Investigate twice."),
        (&THRICE, "Investigate three times."),
        (&EACH, "Each player investigates."),
    ] {
        let effect: &'static Effect = Box::leak(Box::new(Effect::Keyword(effect)));
        assert_eq!(render_ability(&Ability::spell().effect(effect)), text);
    }
}

/// Confront the Unknown joins its sentences with ", then", because the Clues it counts include the
/// one just created.
#[test]
fn investigate_then_a_bonus_that_counts_clues_is_one_sentence() {
    static CLUES: Amount = Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Clue),
        Filter::Whose(&Players::You),
    ])));
    static COUNTED: Effect = sequence(&[
        Effect::Keyword(&ONCE),
        modify(
            target(),
            &[Modification::plus_pt_by(&CLUES, &CLUES)],
            Duration::EndOfTurn,
        ),
    ]);
    static PLAIN: Effect = sequence(&[
        Effect::Keyword(&ONCE),
        modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
    ]);
    static CREATURE: TargetSpec = TargetSpec::creature();
    let text = |effect| render_ability(&Ability::spell().target(&CREATURE).effect(effect));
    let counted = text(&COUNTED);
    assert!(
        counted.starts_with("Investigate, then target creature gets +"),
        "{counted}"
    );
    assert_eq!(
        text(&PLAIN),
        "Investigate. Target creature gets +1/+1 until end of turn."
    );
}

/// Erdwal Illuminator answers an investigation with "an additional time", and Briarbridge Patrol
/// asks about Clues sacrificed and damage dealt to several creatures at once.
#[test]
fn investigating_again_and_the_clues_sacrificed() {
    static AGAIN: Effect = Effect::Keyword(&ONCE);
    static CLUES: Filter = Filter::Subtype(Subtype::Clue);
    static THREE: Condition = Condition::Compare(
        Amount::Tally(
            Players::You,
            Tally::SacrificedMatching(&CLUES),
            Span::ThisTurn,
        ),
        Comparison::AtLeast,
        Amount::Fixed(3),
    );
    static INVESTIGATES: Trigger = Trigger::investigates(Players::You);
    static END: Trigger = Trigger::step(TurnStep::End, Players::EachPlayer);
    static HITS: Trigger = Trigger::deals_damage_to_one_or_more(
        Subject::This,
        Dealing::Any,
        &Filter::Types(Types::CREATURE),
    );
    let first = Ability::triggered(&INVESTIGATES).first_time_each_turn();
    assert_eq!(
        render_ability(&first.effect(&AGAIN)),
        "Whenever you investigate for the first time each turn, investigate an additional time."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&END).only_if(&THREE).effect(&AGAIN)),
        "At the beginning of each end step, if you sacrificed three or more Clues this turn, \
         investigate."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&HITS).effect(&AGAIN)),
        "Whenever this permanent deals damage to one or more creatures, investigate."
    );
}

/// What a trigger's event counted is "that many times", not "that amount times".
#[test]
fn investigating_as_often_as_the_event_counted_says_that_many_times() {
    static AGAIN: Effect = Effect::Keyword(&ONCE);
    static TIMES: Effect = crate::effect::build::do_times(&crate::Amount::Carried, &AGAIN);
    let ability =
        Ability::triggered(&crate::Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&TIMES);
    let said = render_ability(&ability);
    assert!(said.ends_with("investigate that many times."), "{said}");
}
