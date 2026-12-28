//! "Empower Jace N" with its reminder text, and what follows it.

use crate::prelude::{
    Ability, Amount, Filter, Players, Subtype, draw, empower_jace, permanents, sequence, you,
};
use crate::render::render_ability;
use crate::{Effect, KeywordEffect};

/// The reminder text ends in a quotation, which closes the sentence: no full stop follows it.
#[test]
fn empower_jace_spells_its_count_out_in_the_reminder_text() {
    static SIX: Effect = sequence(&[empower_jace(Amount::Fixed(6)), draw(you(), 1)]);
    static ONE: Effect = Effect::Keyword(&KeywordEffect::EmpowerJace(Amount::Fixed(1)));

    static ISLANDS: Effect = Effect::Keyword(&KeywordEffect::EmpowerJace(Amount::Count(
        &permanents(Filter::All(&[
            Filter::Subtype(Subtype::Island),
            Filter::Whose(&Players::You),
        ])),
    )));

    assert_eq!(
        render_ability(&Ability::spell().effect(&SIX)),
        "Empower Jace 6. (Put six loyalty counters on a Jace token you control. If you don't \
         control one, first create a blue Jace planeswalker token with \"[−1]: Surveil 1\" and \
         \"[−3]: Draw a card.\") Draw a card."
    );
    assert!(
        render_ability(&Ability::spell().effect(&ONE))
            .starts_with("Empower Jace 1. (Put a loyalty counter on a Jace token you control.")
    );
    assert!(
        render_ability(&Ability::spell().effect(&ISLANDS)).starts_with(
            "Empower Jace X, where X is the number of Islands you control. (Put X loyalty counters"
        )
    );
}
