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

#[test]
fn life_counts_the_land_cards_the_target_discarded() {
    static TARGET: Players = target_player();
    static DISCARDED: Amount = Amount::Count(&Objects::Matching(
        &Objects::DiscardedBy(&TARGET),
        Filter::Types(Types::LAND),
    ));
    static ABILITY: Ability = Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 2),
            Effect::GainLife {
                player: you(),
                amount: Amount::Times(3, &DISCARDED),
            },
        ]));
    assert_eq!(
        render_ability(&ABILITY),
        "Target player discards two cards. You gain 3 life for each land card discarded this way."
    );
}

#[test]
fn a_bonus_counts_the_poison_counters_of_all_opponents() {
    static POISON: Amount = Amount::PlayerCounters(Players::EachOpponent, CounterKind::Poison);
    static ABILITY: Ability = Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(&POISON, &POISON, PtSigns::Plus)],
    });
    assert_eq!(
        render_ability(&ABILITY),
        "This permanent gets +1/+1 for each poison counter your opponents have."
    );
}
