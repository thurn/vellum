//! "Recruit", which says "you" only where the card records it.

use crate::definition::{CardDef, Face, card};
use crate::prelude::{Effect, Filter, Players, Trigger, Types, when_enters};
use crate::render::{render_ability, render_worded};
use crate::{Ability, KeywordEffect, Wording};

static SOLDIER: CardDef = card(
    "Human Soldier Token",
    &[Face {
        types: Types::CREATURE,
        ..Face::EMPTY
    }],
);

static YOU: KeywordEffect = KeywordEffect::Recruit {
    player: Players::You,
    token: &SOLDIER,
};

/// Patient Instructor says "recruit", and The Queen of Dale, whose trigger is about an opponent,
/// "you recruit".
#[test]
fn recruit_says_you_where_the_card_records_it() {
    static RECRUIT: Effect = Effect::Keyword(&YOU);
    static CASTS: Trigger = Trigger::casts(Players::EachOpponent, Filter::Any);
    assert_eq!(
        render_ability(&when_enters(&RECRUIT)),
        "When this permanent enters, recruit. (Draw a card, then discard a card. If you discarded \
         a nonland card, create a 1/1 white Human Soldier creature token.)"
    );
    assert_eq!(
        render_worded(
            &Ability::triggered(&CASTS).effect(&RECRUIT),
            Wording::of(0).says_you()
        ),
        "Whenever an opponent casts a spell, you recruit. (Draw a card, then discard a card. If \
         you discarded a nonland card, create a 1/1 white Human Soldier creature token.)"
    );
}
