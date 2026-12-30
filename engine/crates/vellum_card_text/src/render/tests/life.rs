use crate::prelude::{
    Ability, Amount, Condition, Effect, Filter, Objects, PaidAmount, Players, Types, gain_life,
    if_then, permanents, you,
};
use crate::render::render_ability;

/// The second sentence of Kaito, Bane of Nightmares's "0: Surveil 2. Then draw a card for each
/// opponent who lost life this turn."
#[test]
fn a_draw_for_each_opponent_who_lost_life_renders_as_its_oracle_sentence() {
    static DRAW: Effect = Effect::Draw {
        player: you(),
        count: Amount::PlayersWho(
            Players::EachOpponent,
            &Condition::LostLifeThisTurn(Players::You),
        ),
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&DRAW)),
        "Draw a card for each opponent who lost life this turn."
    );
}

/// Bloodchief Ascension's and spectacle's question, asked of a player: "if you lost life this
/// turn".
#[test]
fn a_condition_on_lost_life_renders_as_its_oracle_clause() {
    static GAIN: Effect = if_then(Condition::LostLifeThisTurn(you()), &gain_life(you(), 2));
    assert_eq!(
        render_ability(&Ability::spell().effect(&GAIN)),
        "If you lost life this turn, you gain 2 life."
    );
}

/// Converge's count in an effect's amount: "You gain life equal to the number of colors of mana
/// spent to cast this spell", worded as Radiant Flames and Painful Truths word it.
#[test]
fn the_colors_of_mana_spent_render_as_converge_words_them() {
    static GAIN: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Paid(PaidAmount::ColorsSpent),
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&GAIN)),
        "You gain life equal to the number of colors of mana spent to cast this spell."
    );
}

/// The static and resolving forms of "can't gain life": Leyline of Punishment's "Players can't
/// gain life.", Erebos, God of the Dead's "Your opponents can't gain life.", Skullcrack's
/// "Players can't gain life this turn." and "Target player can't gain life for the rest of the
/// game."
#[test]
fn cant_gain_life_renders_as_its_oracle_sentences() {
    use crate::SpecIx;
    use crate::prelude::{Duration, Governed, PlayerRules, RuleChange, When, cant_gain_life};
    static EVERYONE: RuleChange = RuleChange {
        players: Players::EachPlayer,
        what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
        when: When::AsUsual,
    };
    static OPPONENTS: RuleChange = RuleChange {
        players: Players::EachOpponent,
        ..EVERYONE
    };
    static THIS_TURN: Effect = cant_gain_life(Players::EachPlayer, Duration::EndOfTurn);
    static FOREVER: Effect = cant_gain_life(Players::Target(SpecIx::new(0)), Duration::Indefinite);
    static PLAYER: crate::prelude::TargetSpec = crate::prelude::TargetSpec::player();
    assert_eq!(
        render_ability(&Ability::rule_change(&EVERYONE)),
        "Players can't gain life."
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&OPPONENTS)),
        "Your opponents can't gain life."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&THIS_TURN)),
        "Players can't gain life this turn."
    );
    let text = render_ability(&Ability::spell().target(&PLAYER).effect(&FOREVER));
    assert_eq!(
        text,
        "Target player can't gain life for the rest of the game."
    );
}

/// Screaming Nemesis's second sentence: "If a player is dealt damage this way, they can't gain
/// life for the rest of the game."
#[test]
fn a_rule_change_on_a_player_dealt_damage_renders_as_its_oracle_sentence() {
    use crate::SpecIx;
    use crate::prelude::{Duration, cant_gain_life, deal_damage_to_any_target};
    static DAMAGE: Effect = Effect::Sequence(&[
        deal_damage_to_any_target(3),
        if_then(
            Condition::Did,
            &cant_gain_life(Players::Target(SpecIx::new(0)), Duration::Indefinite),
        ),
    ]);
    static ANY: crate::prelude::TargetSpec = crate::prelude::TargetSpec::any_target();
    let text = render_ability(&Ability::spell().target(&ANY).effect(&DAMAGE));
    assert_eq!(
        text,
        "This spell deals 3 damage to any target. If a player is dealt damage this way, they can't gain life for the rest of the game."
    );
}

#[test]
fn game_restrictions_in_one_paragraph_share_a_sentence() {
    use crate::prelude::{Face, Governed, PlayerRules, RuleChange, When};
    static CARD: crate::CardDef = super::one_face(
        "Test restrictions",
        &[Face::EMPTY.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
                when: When::AsUsual,
            }),
            Ability::rule_change(&RuleChange {
                players: Players::EachOpponent,
                what: Governed::Player(PlayerRules::CANT_WIN_GAME),
                when: When::AsUsual,
            })
            .in_paragraph_before(),
        ])],
    );
    assert_eq!(
        super::render(&CARD),
        "You can't lose the game and your opponents can't win the game."
    );
}

#[test]
fn hand_size_uses_the_affected_players_possessive() {
    use crate::prelude::{Governed, HandSize, RuleChange, When};
    static MORE: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::MaximumHandSize(HandSize::Plus(1)),
        when: When::AsUsual,
    };
    static FOUR: RuleChange = RuleChange {
        players: Players::EachOpponent,
        what: Governed::MaximumHandSize(HandSize::Set(4)),
        when: When::AsUsual,
    };
    assert_eq!(
        render_ability(&Ability::rule_change(&MORE)),
        "Your maximum hand size is increased by one."
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&FOUR)),
        "Each opponent's maximum hand size is four."
    );
}

/// Speakeasy Server's "you gain 1 life for each other creature you control": the count says
/// "other creature", not "each other creature", after "for each".
#[test]
fn a_count_of_other_creatures_renders_without_a_second_each() {
    static GAIN: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&GAIN)),
        "You gain 1 life for each other creature you control."
    );
}

#[test]
fn the_most_life_any_player_has_is_the_highest_life_total() {
    static MOST: Amount = Amount::Most(Players::EachPlayer, &Amount::Life(Players::You));
    static EFFECT: Effect = Effect::GainLife {
        player: Players::You,
        amount: MOST,
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&EFFECT)),
        "You gain life equal to the highest life total among all players."
    );
}
