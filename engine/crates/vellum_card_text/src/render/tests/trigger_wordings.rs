//! Phrases of triggered abilities, and of the instructions they join, as Oracle text words
//! them: what "it" names, which instructions share a sentence, and how several targets, players
//! and exiled cards are named.

use super::one_face;
use crate::characteristics::{Colors, Subtype, Subtypes, Types};
use crate::definition::{CardDef, Face};
use crate::prelude::*;
use crate::render::{render, render_ability};
use crate::{CopyException, Dealing, DealtTo, Subject};

/// The rules text of an enchantment with `abilities`.
fn enchantment(abilities: &'static [Ability]) -> String {
    let faces = vec![Face::EMPTY.types(Types::ENCHANTMENT).abilities(abilities)];
    render(Box::leak(Box::new(one_face("Test", faces.leak()))))
}

static CITIZEN: CardDef = one_face(
    "Citizen Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Citizen]))
        .colors(Colors::WHITE.union(Colors::GREEN))
        .power_toughness(1, 1)],
);

/// Doc Ock's Tentacles attaches to "it", the creature that entered.
#[test]
fn a_creature_that_entered_is_it_when_attached_to() {
    static ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::A(creature_you_control()));
    static ATTACH: Effect = may(you(), &attach(this(), Objects::TriggeredOn));
    assert_eq!(
        render_ability(&Ability::triggered(&ENTERS).effect(&ATTACH)),
        "Whenever a creature you control enters, you may attach this permanent to it."
    );
}

/// Soulherder's ability is about each creature exiled, and not "one or more" of them.
#[test]
fn a_permanent_exiled_apart_is_exiled_from_the_battlefield() {
    static EACH: Trigger = Trigger::exiled_from_battlefield(Subject::A(creature()));
    static OTHER: Trigger =
        Trigger::exiled_from_battlefield(Subject::Another(creature_you_control()));
    static DRAWS: Effect = draw(you(), 1);
    assert_eq!(
        render_ability(&Ability::triggered(&EACH).effect(&DRAWS)),
        "Whenever a creature is exiled from the battlefield, draw a card."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&OTHER).effect(&DRAWS)),
        "Whenever another creature you control is exiled from the battlefield, draw a card."
    );
}

/// Impostor Syndrome copies "it", the creature that dealt the damage.
#[test]
fn the_source_of_a_players_damage_is_it_when_copied() {
    static DEALS: Trigger = Trigger::deals_damage(
        Subject::A(creature_you_control()),
        Dealing::Combat,
        DealtTo::Player,
    );
    static COPY: Effect = create_copy_except(you(), Objects::TriggeredOn, ExceptIx::new(0));
    static SYNDROME: CardDef = one_face(
        "Test",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&DEALS).effect(&COPY)])
            .excepts(&[CopyException::NOT_LEGENDARY])],
    );
    assert_eq!(
        render(&SYNDROME),
        "Whenever a creature you control deals combat damage to a player, create a token that's \
         a copy of it, except it isn't legendary."
    );
}

/// Friendly Neighborhood's "green and white" tokens, joined to a life gain as Spiders-Man,
/// Heroic Horde joins its own.
#[test]
fn a_token_says_its_colors_in_pair_order_after_the_life_gained() {
    static BOTH: Effect = sequence(&[gain_life(you(), 3), create_tokens(you(), &CITIZEN, 2)]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&BOTH)),
        "You gain 3 life and create two 1/1 green and white Citizen creature tokens."
    );
}

/// Friendly Neighborhood: "Target creature gets +1/+1 until end of turn for each creature you
/// control."
#[test]
fn a_counted_bonus_says_its_duration_before_the_count() {
    static CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));
    static CREATURE: TargetSpec = TargetSpec::creature();
    static BONUS: Effect = modify(
        target(),
        &[Modification::plus_pt_by(&CREATURES, &CREATURES)],
        Duration::EndOfTurn,
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&CREATURE).effect(&BONUS)),
        "Target creature gets +1/+1 until end of turn for each creature you control."
    );
}

/// Jackal, Genius Geneticist copies a spell, "Then" puts a counter on itself.
#[test]
fn a_counter_after_a_copied_spell_starts_with_then() {
    static CAST: Trigger = Trigger::casts(Players::You, creature());
    static COPY: Effect = sequence(&[
        Effect::CopySpell {
            spells: Objects::TriggeredOn,
            count: Amount::Fixed(1),
            except: None,
            new_targets: false,
            controller: Players::You,
        },
        add_counters(this(), CounterKind::PlusOne, 1),
    ]);
    assert_eq!(
        render_ability(&Ability::triggered(&CAST).effect(&COPY)),
        "Whenever you cast a creature spell, copy that spell. Then put a +1/+1 counter on this \
         permanent."
    );
}

/// Salt Road Skirmish: what is said of two tokens is plural, a change to them and the delayed
/// ability after it, and of one token singular.
#[test]
fn tokens_changed_and_then_sacrificed_are_they_and_them() {
    use crate::effect::build::{modify, sacrifice};
    use crate::prelude::carried_objects_you_control;
    const fn made(count: u8) -> [Effect; 3] {
        [
            create_tokens(you(), &CITIZEN, count),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            delay_with(1, those()),
        ]
    }
    static TWO: Effect = sequence(&const { made(2) });
    static ONE: Effect = sequence(&const { made(1) });
    let said = |effect| {
        let abilities: &'static [Ability] = Box::leak(Box::new([
            Ability::spell().effect(effect),
            Ability::triggered(&const { Trigger::step(TurnStep::End, Players::EachPlayer).next() })
                .effect(&const { sacrifice(carried_objects_you_control()) }),
        ]));
        let faces = Box::leak(Box::new([Face::EMPTY
            .types(Types::SORCERY)
            .abilities(abilities)]));
        render(&one_face("Test Skirmish", faces))
    };
    let two = said(&TWO);
    assert!(two.contains("They gain haste until end of turn."), "{two}");
    assert!(two.contains("acrifice them at the beginning"), "{two}");
    let one = said(&ONE);
    assert!(one.contains("It gains haste until end of turn."), "{one}");
    assert!(one.contains("acrifice it at the beginning"), "{one}");
}

/// Mysterio, Master of Illusion: "Exile those tokens when Mysterio leaves the battlefield."
#[test]
fn tokens_exiled_as_their_source_leaves_are_those_tokens() {
    static MADE: Effect = sequence(&[create_tokens(you(), &CITIZEN, 2), delay_with(1, those())]);
    static MASTER: [Ability; 2] = [
        Ability::triggered(&Trigger::ENTERS).effect(&MADE),
        Ability::triggered(&Trigger::LEAVES.next()).effect(&exile(carried_object())),
    ];
    assert_eq!(
        enchantment(&MASTER),
        "When this enchantment enters, create two 1/1 green and white Citizen creature tokens. \
         Exile those tokens when this enchantment leaves the battlefield."
    );
}

/// Shocker, Unshakable: "2 damage to target creature and 2 damage to that creature's
/// controller."
#[test]
fn damage_to_a_target_and_its_controller_names_both_amounts() {
    static CREATURE: TargetSpec = TargetSpec::creature();
    static SHOCK: Effect = Effect::DealDamage {
        to: Recipients::Both(its_controller(), target()),
        amount: Amount::Fixed(2),
    };
    assert_eq!(
        render_ability(&Ability::spell().target(&CREATURE).effect(&SHOCK)),
        "This spell deals 2 damage to target creature and 2 damage to that creature's controller."
    );
}

/// Spider-Sense lists two kinds of spell before the ability, and Consign to Memory names its one
/// kind after it.
#[test]
fn a_target_spell_or_triggered_ability_lists_several_kinds_of_spell_first() {
    static KINDS: TargetSpec = TargetSpec::one(
        TargetKind::SpellOrTriggeredAbility,
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    );
    static COLORLESS: TargetSpec =
        TargetSpec::one(TargetKind::SpellOrTriggeredAbility, Filter::Colorless);
    static COUNTER: Effect = counter(target());
    let counters = |spec| render_ability(&Ability::spell().target(spec).effect(&COUNTER));
    assert_eq!(
        counters(&KINDS),
        "Counter target instant spell, sorcery spell, or triggered ability."
    );
    assert_eq!(
        counters(&COLORLESS),
        "Counter target triggered ability or colorless spell."
    );
}

/// The Death of Gwen Stacy's second chapter.
#[test]
fn players_who_declined_are_named_together() {
    static OFFER: Effect = for_each_player(
        each_player(),
        &sequence(&[
            may(that_player(), &discard(that_player(), 1)),
            if_then(
                Condition::Not(&Condition::Did),
                &lose_life(that_player(), 3),
            ),
        ]),
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&OFFER)),
        "Each player may discard a card. Each player who doesn't loses 3 life."
    );
}

/// The Death of Gwen Stacy's third chapter.
#[test]
fn several_players_graveyards_are_plural() {
    static PLAYERS: TargetSpec = TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any);
    static EXILE: Effect = exile(cards_in(
        Zone::Graveyard,
        &nth_target_player(0),
        Filter::Any,
    ));
    assert_eq!(
        render_ability(&Ability::spell().target(&PLAYERS).effect(&EXILE)),
        "Exile any number of target players' graveyards."
    );
}

/// The Spot's Portal: "You lose 2 life unless you control a Villain."
#[test]
fn life_lost_without_a_permanent_says_unless() {
    static NO_VILLAIN: Effect = if_then(
        Condition::Not(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Villain),
                yours(),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        &lose_life(you(), 2),
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&NO_VILLAIN)),
        "You lose 2 life unless you control a Villain."
    );
}

/// Unstable Experiment: "Target player draws a card, then up to one target creature you control
/// connives."
#[test]
fn a_target_connives_in_the_sentence_of_the_draw_before_it() {
    static TARGETS: [TargetSpec; 2] = [
        TargetSpec::player(),
        TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
    ];
    static DRAW: Effect = sequence(&[
        draw(target_player(), 1),
        Effect::Keyword(&KeywordEffect::Connive {
            objects: nth_target(1),
            count: Amount::Fixed(1),
        }),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().targeting(&TARGETS).effect(&DRAW)),
        "Target player draws a card, then up to one target creature you control connives."
    );
}

/// Urban Retreat's cost names who controls the creature once, whether or not its filter does.
#[test]
fn a_returned_creature_is_you_control_once() {
    static TAPPED: Filter = Filter::All(&[creature(), Filter::Tapped]);
    static YOURS: Filter = Filter::All(&[creature(), Filter::Tapped, yours()]);
    static RETURN_TAPPED: [CostPart; 1] = [CostPart::return_to_hand(TAPPED)];
    static RETURN_YOURS: [CostPart; 1] = [CostPart::return_to_hand(YOURS)];
    static DRAW: Effect = draw(you(), 1);
    for parts in [&RETURN_TAPPED, &RETURN_YOURS] {
        let ability = Ability::activated(Cost::of(mana("{2}"), parts)).effect(&DRAW);
        assert_eq!(
            render_ability(&ability),
            "{2}, Return a tapped creature you control to its owner's hand: Draw a card."
        );
    }
}

/// The Spot, Living Portal exiles two targets in one sentence and returns "the exiled cards",
/// where a face that exiles one card returns "the exiled card".
#[test]
fn two_exiled_targets_share_a_sentence_and_return_as_several_cards() {
    static TWO: Effect = sequence(&[exile_linked(nth_target(0)), exile_linked(nth_target(1))]);
    static TARGETS: [TargetSpec; 2] = [
        TargetSpec::up_to_one(TargetKind::Permanent, nonland()),
        TargetSpec::up_to_one(TargetKind::GraveyardCard, creature()),
    ];
    static ONE: Effect = exile_linked(target());
    static BACK: Effect = return_to_hand(exiled_with_this());
    static PORTAL: [Ability; 2] = [
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&TARGETS)
            .effect(&TWO),
        Ability::triggered(&Trigger::LEAVES).effect(&BACK),
    ];
    static IMPRINT: [Ability; 2] = [
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&TARGETS)
            .effect(&ONE),
        Ability::triggered(&Trigger::LEAVES).effect(&BACK),
    ];
    assert_eq!(
        enchantment(&PORTAL),
        "When this enchantment enters, exile up to one target nonland permanent and up to one \
         target creature card from a graveyard.\nWhen this enchantment leaves the battlefield, \
         return the exiled cards to their owners' hands."
    );
    assert!(
        enchantment(&IMPRINT).ends_with("return the exiled card to its owner's hand."),
        "one exiled card is singular"
    );
}

/// The Spot, Living Portal: "When The Spot dies, put him on the bottom of his owner's library."
#[test]
fn a_dead_creature_moved_by_its_own_trigger_is_it() {
    static BOTTOM: Effect = put_into_library(
        Objects::TriggeredOnIn(Zone::Graveyard),
        LibraryPosition::Bottom,
    );
    assert_eq!(
        render_ability(&Ability::triggered(&Trigger::DIES).effect(&BOTTOM)),
        "When this permanent dies, put it on the bottom of its owner's library."
    );
}

/// Bestial Menace: one instruction that makes several tokens is one sentence.
#[test]
fn tokens_created_together_are_listed_in_one_sentence() {
    static THREE: Effect = crate::effect::build::create_tokens_together(
        you(),
        &[(&CITIZEN, 1), (&CITIZEN, 1), (&CITIZEN, 1)],
    );
    let one = "a 1/1 green and white Citizen creature token";
    assert_eq!(
        render_ability(&Ability::spell().effect(&THREE)),
        format!("Create {one}, {one}, and {one}.")
    );
}

/// Circle of Affliction: a spell of the chosen color deals damage too, so the text says "a source"
/// where a filter names only a color, and "a creature" where it names one.
#[test]
fn what_deals_you_damage_is_a_source_when_only_its_color_is_named() {
    static CHOSEN: Trigger = Trigger::deals_damage_to(
        Subject::A(Filter::Chosen(ChosenKind::Color)),
        Players::You,
        false,
    );
    static RED: Trigger =
        Trigger::deals_damage_to(Subject::A(Filter::Colors(Colors::RED)), Players::You, false);
    static CREATURE: Trigger =
        Trigger::deals_damage_to(Subject::A(creature()), Players::You, false);
    static DRAWS: Effect = draw(you(), 1);
    for (trigger, source) in [
        (&CHOSEN, "a source of the chosen color"),
        (&RED, "a red source"),
        (&CREATURE, "a creature"),
    ] {
        assert_eq!(
            render_ability(&Ability::triggered(trigger).effect(&DRAWS)),
            format!("Whenever {source} deals damage to you, draw a card.")
        );
    }
}
