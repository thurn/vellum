use crate::prelude::{
    Ability, Amount, CardDef, CastingKind, Colors, Comparison, Condition, Effect, Filter, Players,
    Subtype, Subtypes, Supertypes, Types, create_attacking_tokens, create_tokens, destroy,
    discard_cards, draw, each_player, for_each_player, hand_of, if_else, if_then, lose_life, may,
    sequence, target, that_player, unprinted_token, you,
};
use crate::render::{render_ability, render_worded};
use crate::{Join, Wording};

static RAT: CardDef = unprinted_token(
    "Rat Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Rat]),
    Colors::BLACK,
    Some((1, 1)),
)
.card();

/// Shredder's Technique: one destruction on both branches, and a life loss only on the
/// enchantment's.
#[test]
fn a_destruction_that_asks_what_was_destroyed_renders_as_two_sentences() {
    static EFFECT: Effect = if_else(
        Condition::Is(target(), Filter::Types(Types::ENCHANTMENT)),
        &sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(
                    Amount::DestroyedThisWay,
                    Comparison::MoreThan,
                    Amount::Fixed(0),
                ),
                &lose_life(you(), 2),
            ),
        ]),
        &destroy(target()),
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&EFFECT)),
        "Destroy it. If an enchantment was destroyed this way, you lose 2 life."
    );
}

/// The Last Ronin's Technique: the same tokens, which arrive attacking if the cost was paid.
#[test]
fn tokens_that_arrive_attacking_for_a_cost_are_said_once() {
    static EFFECT: Effect = if_else(
        Condition::Paid(CastingKind::Sneak),
        &create_attacking_tokens(you(), &RAT, 3, Players::EachOpponent),
        &create_tokens(you(), &RAT, 3),
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&EFFECT)),
        "Create three 1/1 black Rat creature tokens. If this spell's sneak cost was paid, they enter tapped \
         and attacking."
    );
}

/// Raphael's Technique: "may" governs both verbs.
#[test]
fn each_player_may_discard_and_draw_in_one_sentence() {
    static EFFECT: Effect = for_each_player(
        each_player(),
        &may(
            that_player(),
            &sequence(&[
                discard_cards(hand_of(&that_player())),
                draw(that_player(), 7),
            ]),
        ),
    );
    assert_eq!(
        render_worded(
            &Ability::spell().effect(&EFFECT),
            Wording::of(0).joined(&[Join::And])
        ),
        "Each player may discard their hand and draw seven cards."
    );
}
