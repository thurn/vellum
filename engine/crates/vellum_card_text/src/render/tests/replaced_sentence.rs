//! A sentence that replaces the one before it, and an ability word in the middle of a spell,
//! against Oracle text.

use super::{one_face, render};
use crate::prelude::{
    Ability, Amount, CardDef, Comparison, Condition, Cost, Duration, Effect, Face, Filter,
    FlavorWord, Modification, Players, Span, Tally, TargetSpec, Types, draw, gain_life, if_else,
    modify, permanents, target, you,
};

const LANDFALL: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);
const MORBID: Condition = Condition::Compare(
    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

const fn gets(power: i8, toughness: i8) -> Effect {
    match (power, toughness) {
        (-1, -1) => modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ),
        _ => modify(
            target(),
            &[Modification::ModifyPt(-13, -13)],
            Duration::EndOfTurn,
        ),
    }
}

/// Mysteries of the Deep: the condition before the alternative.
#[test]
fn a_word_begins_the_paragraph_of_the_alternative() {
    static MYSTERIES: CardDef = one_face(
        "Test Mysteries",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .abilities(&[Ability::spell().effect(&if_else(
                LANDFALL,
                &draw(you(), 3),
                &draw(you(), 2),
            ))])
            .flavor_words(&[FlavorWord::instead_if(0, "Landfall")])],
    );
    assert_eq!(
        render(&MYSTERIES),
        "Draw two cards.\nLandfall — If you had a land enter the battlefield under your control \
         this turn, draw three cards instead."
    );
}

/// Tragic Slip: the condition after the alternative, which names the target again.
#[test]
fn a_condition_can_follow_the_alternative() {
    static SLIP: CardDef = one_face(
        "Test Slip",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&if_else(MORBID, &gets(-13, -13), &gets(-1, -1)))])
            .flavor_words(&[FlavorWord::instead_last(0, "Morbid")])],
    );
    assert_eq!(
        render(&SLIP),
        "Target creature gets -1/-1 until end of turn.\nMorbid — That creature gets -13/-13 \
         until end of turn instead if a creature died this turn."
    );
}

/// Mine Worker: an activated ability with no word, whose condition needs both names.
#[test]
fn an_activated_ability_says_both_sentences_in_one_paragraph() {
    const PLANT: Condition = Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Named("Power Plant Worker"),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    );
    const TOWER: Condition = Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Named("Tower Worker"),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    );
    static WORKER: CardDef = one_face(
        "Test Worker",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::activated(Cost::TAP).effect(&if_else(
                Condition::All(&[PLANT, TOWER]),
                &gain_life(you(), 3),
                &gain_life(you(), 1),
            ))])
            .flavor_words(&[FlavorWord::instead_if(0, "")])],
    );
    assert_eq!(
        render(&WORKER),
        "{T}: You gain 1 life. If you control creatures named Power Plant Worker and Tower \
         Worker, you gain 3 life instead."
    );
}

/// "Draw a card. / Addendum — You gain 1 life.": a word before a last sentence that replaces
/// nothing.
#[test]
fn a_word_begins_a_last_sentence_that_adds_to_the_others() {
    static ADDED: CardDef = one_face(
        "Test Addendum",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&Effect::Sequence(&[
                draw(you(), 1),
                Effect::If {
                    condition: MORBID,
                    then: &gain_life(you(), 1),
                    otherwise: None,
                },
            ]))])
            .flavor_words(&[FlavorWord::last(0, "Addendum")])],
    );
    assert_eq!(
        render(&ADDED),
        "Draw a card.\nAddendum — If a creature died this turn, you gain 1 life."
    );
}
