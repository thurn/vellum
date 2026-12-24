//! A process repeated after its first pass ([`Effect::Repeat`]): at its player's choice, or
//! while a condition holds.

use crate::Types;
use crate::ability::Ability;
use crate::effect::build::{
    may_repeat, repeat_while, return_to_hand, reveal, those, top_of_library, you,
};
use crate::effect::{Amount, Condition, Effect, Players};
use crate::filter::Filter;

use super::super::render_ability;

/// A process its player may repeat, as Ad Nauseam's: "You may repeat this process any number
/// of times" closes the body's sentences.
#[test]
fn a_process_its_player_may_repeat_renders_as_its_last_sentence() {
    static BODY: Effect = Effect::Sequence(&[
        reveal(top_of_library(&Players::You, 1)),
        return_to_hand(those()),
        Effect::LoseLife {
            player: you(),
            amount: Amount::ManaValue(those()),
        },
    ]);
    static REPEAT: Effect = may_repeat(you(), &BODY);
    assert_eq!(
        render_ability(&Ability::spell().effect(&REPEAT)),
        "Reveal the top card of your library and put that card into your hand. You lose life \
         equal to that card's mana value. You may repeat this process any number of times."
    );
}

/// A process repeated while what it did satisfies a condition, as Countryside Crusher's
/// upkeep trigger repeats while it reveals lands.
#[test]
fn a_process_repeated_while_a_condition_holds_renders_its_condition() {
    static IS_LAND: Condition = Condition::Is(those(), Filter::Types(Types::LAND));
    static BODY: Effect = reveal(top_of_library(&Players::You, 1));
    static CRUSHER: Effect = repeat_while(you(), &BODY, &IS_LAND);
    assert_eq!(
        render_ability(&Ability::spell().effect(&CRUSHER)),
        "Reveal the top card of your library. If it's a land card, repeat this process."
    );
}

#[test]
fn a_conditional_action_joins_the_repeat_instruction() {
    use crate::effect::build::{
        add_counters, create_tokens, mill, repeat_while_then, sequence, this,
    };
    use crate::{CardDef, Colors, CounterKind, Face, Subtype, Subtypes, card};

    static TOKEN: CardDef = card(
        "Insect Token",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .subtypes(Subtypes::of(&[Subtype::Insect]))
            .colors(Colors::BLACK.union(Colors::GREEN))
            .power_toughness(1, 1)],
    );
    static BODY: Effect = sequence(&[create_tokens(you(), &TOKEN, 1), mill(you(), 1)]);
    static ACTION: Effect = add_counters(this(), CounterKind::Loyalty, 1);
    static REPEAT: Effect = repeat_while_then(
        you(),
        &BODY,
        &Condition::Is(those(), Filter::Subtype(Subtype::Insect)),
        &ACTION,
    );
    let rules = render_ability(&Ability::loyalty(1).effect(&REPEAT));
    assert!(
        rules.contains(
            "Create a 1/1 black and green Insect creature token, then mill a card. If an Insect card was milled this way, put a loyalty counter on "
        ),
        "{rules}",
    );
    assert!(rules.ends_with(" and repeat this process."));
}

#[test]
fn a_legendary_cards_own_off_battlefield_characteristics_render_as_one_clause() {
    use crate::effect::build::this;
    use crate::render::render_ability_of;
    use crate::{
        Amount, CardDef, Face, FaceIx, LayerSpec, Modification, Subtype, Supertypes, card,
    };

    static STATIC: Ability = Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: Some(Condition::Not(&Condition::OnBattlefield(this()))),
        modifications: &[
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtype(Subtype::Insect),
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
        ],
    });
    static WALKER: CardDef = card(
        "Test Walker",
        &[Face::EMPTY
            .types(Types::PLANESWALKER)
            .supertypes(Supertypes::LEGENDARY)
            .abilities(&[STATIC])],
    );
    assert_eq!(
        render_ability_of(&WALKER, FaceIx::FRONT, &STATIC),
        "As long as Test Walker isn't on the battlefield, it's a 1/1 Insect creature in addition to its other types."
    );
}

/// Another Round's "repeat this process X more times", whose X is the passes after the first, and
/// Calamity, Galloping Inferno's "Repeat this process once."
#[test]
fn a_process_done_again_a_number_of_times_says_how_many_more() {
    use crate::effect::build::{do_times, draw, sequence};

    static BODY: Effect = sequence(&[
        reveal(top_of_library(&Players::You, 1)),
        return_to_hand(those()),
        draw(you(), 1),
    ]);
    static MORE: Effect = do_times(&Amount::Plus(1, &Amount::X), &BODY);
    static ONCE: Effect = do_times(&Amount::Fixed(2), &BODY);
    let more = render_ability(&Ability::spell().effect(&MORE));
    assert!(
        more.ends_with("hen repeat this process X more times."),
        "{more}"
    );
    let once = render_ability(&Ability::spell().effect(&ONCE));
    assert!(once.ends_with("epeat this process once."), "{once}");
}
