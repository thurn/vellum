//! What an ability asks of the card a player just discarded, as Creeping Dread does.

use crate::prelude::*;
use crate::render::render_ability;

#[test]
fn each_opponent_is_asked_about_the_card_they_discarded() {
    static ABILITY: Ability = Ability::spell().effect(&sequence(&[
        discard(each_player(), 1),
        for_each_player(
            each_opponent(),
            &if_then(
                exists(&Objects::Matching(
                    &Objects::DiscardedBy(&Players::ThatPlayer),
                    Filter::SharesCardTypeWith(&Objects::DiscardedBy(&Players::You)),
                )),
                &lose_life(that_player(), 3),
            ),
        ),
    ]));
    assert_eq!(
        render_ability(&ABILITY),
        "Each player discards a card. Each opponent who discarded a card that shares a card type \
         with the card you discarded loses 3 life."
    );
}
