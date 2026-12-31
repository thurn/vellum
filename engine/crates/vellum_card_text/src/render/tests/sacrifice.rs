//! Sacrificing a number of permanents of a player's choice, and annihilator, against the
//! Oracle text of Barter in Blood, Eldrazi Ravager and Ulamog's Crusher.

use super::{one_face, render};
use crate::prelude::{
    Ability, Amount, CardDef, Condition, CounterKind, Effect, Face, Filter, Objects, Players,
    TargetSpec, Types, defending_player, discard, draw, exile, gain_life, if_then, lose_life, may,
    sacrifice, sacrifice_chosen, sequence, target_player, this, top_of_library_amount, when_enters,
    whenever_attacks, you,
};

#[test]
fn a_paired_trigger_joins_instructions_for_each_subject() {
    static INSTRUCTIONS: Effect = sequence(&[
        sacrifice_chosen(
            target_player(),
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            1,
        ),
        discard(target_player(), 1),
        lose_life(target_player(), 3),
        draw(you(), 1),
        gain_life(you(), 3),
    ]);
    static OPPONENT: TargetSpec = TargetSpec::opponent();
    static CARD: CardDef = one_face(
        "Test Paired Trigger",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&[
            when_enters(&INSTRUCTIONS).target(&OPPONENT),
            whenever_attacks(&INSTRUCTIONS)
                .target(&OPPONENT)
                .in_paragraph_before(),
        ])],
    );
    assert_eq!(
        render(&CARD),
        "Whenever this creature enters or attacks, target opponent sacrifices a creature or \
         planeswalker of their choice, discards a card, and loses 3 life. You draw a card and gain 3 life."
    );
}

#[test]
fn instructions_for_different_players_keep_their_subjects() {
    use crate::SpecIx;
    use crate::render::render_ability;

    const SECOND: Players = Players::Target(SpecIx::new(1));
    static TARGETS: [TargetSpec; 2] = [TargetSpec::opponent(), TargetSpec::player()];
    static INSTRUCTIONS: Effect = sequence(&[
        sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
        discard(SECOND, 1),
        lose_life(SECOND, 3),
        draw(you(), 1),
        gain_life(Players::EachOpponent, 3),
    ]);
    let ability = Ability::spell().targeting(&TARGETS).effect(&INSTRUCTIONS);
    assert_eq!(
        render_ability(&ability),
        "Target opponent sacrifices a creature of their choice. Target player discards a card. \
         That player loses 3 life. Draw a card. Each opponent gains 3 life."
    );
}

/// Barter in Blood: "Each player sacrifices two creatures of their choice."
#[test]
fn a_number_of_permanents_of_a_players_choice_renders_with_their_choice() {
    static BARTER: CardDef = one_face(
        "Test Barter",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sacrifice_chosen(
                Players::EachPlayer,
                Filter::Types(Types::CREATURE),
                2,
            ))])],
    );
    assert_eq!(
        render(&BARTER),
        "Each player sacrifices two creatures of their choice."
    );
}

/// Ulamog's Crusher's and Eldrazi Ravager's annihilator, with Oracle's reminder text.
#[test]
fn annihilator_renders_as_its_keyword_with_reminder_text() {
    static CRUSHER: CardDef = one_face(
        "Test Crusher",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(8, 8)
            .abilities(&[Ability::annihilator(2)])],
    );
    static RAVAGER: CardDef = one_face(
        "Test Ravager",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(4, 4)
            .abilities(&[Ability::annihilator(1)])],
    );
    assert_eq!(
        render(&CRUSHER),
        "Annihilator 2 (Whenever this creature attacks, defending player sacrifices two \
         permanents of their choice.)"
    );
    assert_eq!(
        render(&RAVAGER),
        "Annihilator 1 (Whenever this creature attacks, defending player sacrifices a \
         permanent of their choice.)"
    );
    assert_eq!(CRUSHER.front().abilities[0].annihilator_count(), Some(2));
}

/// The same trigger written out, as a card would say it with a filter: "Whenever this
/// creature attacks, defending player sacrifices a creature of their choice."
#[test]
fn defending_player_renders_by_name() {
    use crate::prelude::Trigger;
    static RAIDER: CardDef = one_face(
        "Test Raider",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .abilities(&[
                Ability::triggered(&Trigger::ATTACKS).effect(&sacrifice_chosen(
                    defending_player(),
                    Filter::Types(Types::CREATURE),
                    1,
                )),
            ])],
    );
    assert_eq!(
        render(&RAIDER),
        "Whenever this creature attacks, defending player sacrifices a creature of their choice."
    );
}

#[test]
fn keep_by_type_renders_separate_categories_and_a_union_category() {
    use crate::effect::build::keep_by_type_sacrifice_rest;
    use crate::render::render_ability;

    const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));
    const CATEGORIES: &[Types] = &[
        Types::ARTIFACT,
        Types::CREATURE,
        Types::ENCHANTMENT,
        Types::PLANESWALKER,
    ];
    const UNION: Types = Types::CREATURE.union(Types::PLANESWALKER);
    const SEPARATE: Ability = Ability::spell().effect(&keep_by_type_sacrifice_rest(
        Players::EachOpponent,
        NONLAND,
        CATEGORIES,
    ));
    const CHOICE: Ability = Ability::spell().effect(&keep_by_type_sacrifice_rest(
        Players::EachPlayer,
        Filter::Types(UNION),
        &[UNION],
    ));
    assert_eq!(
        render_ability(&SEPARATE),
        "Each opponent chooses an artifact, a creature, an enchantment, and a planeswalker from among the nonland permanents they control, then sacrifices the rest."
    );
    assert_eq!(
        render_ability(&CHOICE),
        "Each player chooses a creature or planeswalker they control, then sacrifices the rest."
    );
}

#[test]
fn choose_by_type_renders_what_is_chosen_apart_from_what_is_sacrificed() {
    use crate::effect::build::choose_by_type_sacrifice_rest;
    use crate::render::render_ability;

    const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));
    const CHOSEN: Ability = Ability::spell().effect(&choose_by_type_sacrifice_rest(
        Players::EachPlayer,
        Filter::Any,
        NONLAND,
        &[Types::ARTIFACT, Types::CREATURE],
    ));
    assert_eq!(
        render_ability(&CHOSEN),
        "For each player, you choose from among the permanents that player controls an artifact \
         and a creature. Then each player sacrifices all other nonland permanents they control."
    );
}

#[test]
fn a_filter_of_named_objects_reads_other_than() {
    use crate::prelude::{Objects, Trigger, may, this};
    use crate::render::render_ability;

    static THEM: Filter = Filter::AnyOf(&[
        Filter::OneOf(&Objects::TriggeredOn),
        Filter::OneOf(&Objects::This),
    ]);
    static OTHER: Effect = may(you(), &sacrifice_chosen(you(), Filter::Not(&THEM), 1));
    static ALONE: Effect = sacrifice_chosen(you(), Filter::Not(&Filter::OneOf(&this())), 1);
    assert_eq!(
        render_ability(&Ability::triggered(&Trigger::ATTACKS).effect(&OTHER)),
        "Whenever this permanent attacks, you may sacrifice a permanent other than that creature \
         or this permanent."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&Trigger::ATTACKS).effect(&ALONE)),
        "Whenever this permanent attacks, sacrifice a permanent other than this permanent."
    );
}

#[test]
fn an_unlimited_optional_discard_reads_any_number() {
    use crate::prelude::discard_up_to;
    use crate::render::render_ability;

    static ANY: Effect = discard_up_to(you(), u8::MAX);
    assert_eq!(
        render_ability(&Ability::spell().effect(&ANY)),
        "You may discard any number of cards."
    );
}

#[test]
fn conditions_name_the_permanents_sacrificed_and_the_zone_cast_from() {
    use crate::prelude::{
        Amount, Comparison, Condition, Objects, Span, Tally, Trigger, TurnStep, Zone,
    };
    use crate::render::render_ability;

    static SACRIFICED: Condition = Condition::Compare(
        Amount::Tally(Players::You, Tally::PermanentsSacrificed, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    );
    static FROM_HAND: Condition = Condition::CastFrom(Objects::This, Zone::Hand);
    static DRAW: Effect = draw(you(), 1);
    static YOUR_END_STEP: Trigger = Trigger::step(TurnStep::End, Players::You);
    assert_eq!(
        render_ability(
            &Ability::triggered(&YOUR_END_STEP)
                .only_if(&SACRIFICED)
                .effect(&DRAW)
        ),
        "At the beginning of your end step, if you sacrificed a permanent this turn, draw a card."
    );
    assert_eq!(
        render_ability(&when_enters(&DRAW).only_if(&FROM_HAND)),
        "When this permanent enters, if you cast it from your hand, draw a card."
    );
}

#[test]
fn the_players_who_cant_sacrifice_are_among_those_the_sacrifice_names() {
    const fn breaks(players: Players) -> [Effect; 2] {
        [
            sacrifice_chosen(players, Filter::Types(Types::CREATURE), 1),
            discard(Players::Unable, 1),
        ]
    }
    static OPPONENTS: [Effect; 2] = breaks(Players::EachOpponent);
    static EVERYONE: [Effect; 2] = breaks(Players::EachPlayer);
    static OPPONENTS_BREAK: CardDef = one_face(
        "Test Breaker",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&OPPONENTS))])],
    );
    static EVERYONE_BREAKS: CardDef = one_face(
        "Test Shatterer",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&EVERYONE))])],
    );
    assert_eq!(
        render(&OPPONENTS_BREAK),
        "Each opponent sacrifices a creature of their choice. Each opponent who can't discards a \
         card."
    );
    assert_eq!(
        render(&EVERYONE_BREAKS),
        "Each player sacrifices a creature of their choice. Each player who can't discards a card."
    );
}

/// Those who can't after "each player" are not always the ones an instruction names.
#[test]
fn the_opponents_who_cant_discard_are_named_after_each_player() {
    static CARD: CardDef = one_face(
        "Test Whisper",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&[
                discard(Players::EachPlayer, 1),
                lose_life(Players::OpponentsUnable, 3),
            ]))])],
    );
    assert_eq!(
        render(&CARD),
        "Each player discards a card. Each opponent who can't loses 3 life."
    );
}

/// Rotisserie Elemental counts the counters it had, and names itself, not "the sacrificed
/// permanent".
#[test]
fn a_sacrificed_source_is_named_as_itself() {
    use crate::render::render_ability;
    static COUNTERS: Amount = Amount::Counters(Objects::Sacrificed, CounterKind::Skewer);
    static EFFECT: Effect = sequence(&[
        may(you(), &sacrifice(this())),
        if_then(
            Condition::Did,
            &exile(top_of_library_amount(&Players::You, &COUNTERS)),
        ),
    ]);
    assert_eq!(
        render_ability(&when_enters(&EFFECT)),
        "When this permanent enters, you may sacrifice it. If you do, exile the top X cards of \
         your library, where X is the number of skewer counters on this permanent."
    );
}

/// The sacrifice that a cast at instant speed leads to is its controller's, whoever that is by the
/// cleanup step ([`crate::Ability::FLASH_SACRIFICE`]).
#[test]
fn a_flash_sacrifice_names_the_controller() {
    assert_eq!(
        crate::render::render_ability(&crate::Ability::FLASH_SACRIFICE),
        "At the beginning of the next cleanup step, its controller sacrifices it."
    );
}
