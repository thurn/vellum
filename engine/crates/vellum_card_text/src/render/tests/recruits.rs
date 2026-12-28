//! "Recruit", which says who does it only after a trigger about another player.

use crate::definition::{CardDef, Face, card};
use crate::prelude::{Effect, Filter, Players, Trigger, Types, when_enters};
use crate::render::render_ability;
use crate::{Ability, KeywordEffect};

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

/// Patient Instructor's trigger is about itself, and The Queen of Dale's about an opponent.
#[test]
fn recruit_names_its_player_after_a_trigger_about_another() {
    static RECRUIT: Effect = Effect::Keyword(&YOU);
    static CASTS: Trigger = Trigger::casts(Players::EachOpponent, Filter::Any);
    assert_eq!(
        render_ability(&when_enters(&RECRUIT)),
        "When this permanent enters, recruit. (Draw a card, then discard a card. If you discarded \
         a nonland card, create a 1/1 white Human Soldier creature token.)"
    );
    assert_eq!(
        render_ability(&Ability::triggered(&CASTS).effect(&RECRUIT)),
        "Whenever an opponent casts a spell, you recruit. (Draw a card, then discard a card. If \
         you discarded a nonland card, create a 1/1 white Human Soldier creature token.)"
    );
}
