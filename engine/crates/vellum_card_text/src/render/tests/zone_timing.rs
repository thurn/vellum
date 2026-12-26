//! How zone verbs, durations and trigger timing are worded, against the Oracle text of the cards
//! whose drafts use each wording.

use crate::definition::{CardDef, Face, card};
use crate::effect::{Amount, PreventSide, Prevention, Recipients};
use crate::prelude::{
    Ability, Duration, Effect, Filter, Keywords, LibraryPosition, Modification, Objects, Players,
    Subtype, TargetKind, TargetSpec, TurnStep, Types, cards_in, create_tokens, discard,
    each_opponent, exists, gain_life, lose_life, may, modify, permanents, prevent_damage,
    put_into_library, return_to_hand, sequence, shuffle, target, target_player, this,
    this_card_in_graveyard, when_enters, you,
};
use crate::render::{render, render_ability};
use crate::trigger::{Subject, Trigger, TriggerEvent};
use crate::{Reference, Stat, Wording, ids::Zone};

#[track_caller]
fn assert_says(ability: &Ability, expected: &str) {
    assert_eq!(render_ability(ability), expected);
}

/// Shard of the Void Dragon: only creatures and planeswalkers die.
#[test]
fn a_noncreature_that_dies_or_is_exiled_is_put_into_a_graveyard() {
    static ARTIFACT: Trigger = Trigger::of(
        TriggerEvent::DiesOrExiled,
        Subject::A(Filter::Types(Types::ARTIFACT)),
    );
    static GAIN: Effect = gain_life(you(), 1);
    assert_says(
        &Ability::triggered(&ARTIFACT).effect(&GAIN),
        "Whenever an artifact is put into a graveyard from the battlefield or is put into exile \
         from the battlefield, you gain 1 life.",
    );
}

/// Myr Mindservant and Lantern of Insight: a shuffle that is all the ability does.
#[test]
fn a_shuffle_alone_says_your_library_and_nothing_for_another_player() {
    static YOURS: Effect = shuffle(you());
    static THEIRS: Effect = shuffle(target_player());
    static SPELL_0: Ability = Ability::spell()
        .target(&TargetSpec::player())
        .effect(&THEIRS);
    assert_says(&Ability::spell().effect(&YOURS), "Shuffle your library.");
    assert_says(&SPELL_0, "Target player shuffles.");
}

/// Nullmage Advocate and Kederekt Leviathan.
#[test]
fn several_cards_go_to_their_hand_or_their_owners_hands() {
    static OPPONENTS: Effect = return_to_hand(target());
    static OTHERS: Effect = return_to_hand(Objects::Other(&permanents(Filter::Not(
        &Filter::Types(Types::LAND),
    ))));
    static SPELL_1: Ability = Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::GraveyardCard,
            Filter::Owned(&Players::EachOpponent),
        ))
        .effect(&OPPONENTS);
    assert_says(
        &SPELL_1,
        "Return two target cards from an opponent's graveyard to their hand.",
    );
    assert_says(
        &when_enters(&OTHERS),
        "When this permanent enters, return all other nonland permanents to their owners' hands.",
    );
}

/// March from the Tomb: a total the targets share comes before their zone.
#[test]
fn a_shared_total_is_said_before_your_graveyard() {
    static RETURN: Effect = crate::prelude::return_to_battlefield(target());
    static SPELL_2: Ability = Ability::spell()
        .target(
            &TargetSpec::up_to(
                u8::MAX,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Owned(&Players::You)]),
            )
            .total_at_most(Stat::ManaValue, &Amount::Fixed(8)),
        )
        .effect(&RETURN);
    assert_says(
        &SPELL_2,
        "Return any number of target creature cards with total mana value 8 or less from your \
         graveyard to the battlefield.",
    );
}

/// Enemy of Enlightenment: all opponents' hands together.
#[test]
fn a_count_over_every_opponent_names_your_opponents() {
    static GAIN: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Count(&cards_in(Zone::Hand, &Players::EachOpponent, Filter::Any)),
    };
    let text = render_ability(&Ability::spell().effect(&GAIN));
    assert!(text.contains("your opponents' hands"), "{text}");
}

/// Vulshok Battlemaster.
#[test]
fn every_equipment_is_said_to_be_on_the_battlefield() {
    static ATTACH: Effect = Effect::Attach {
        objects: permanents(Filter::Subtype(Subtype::Equipment)),
        to: this(),
    };
    assert_says(
        &when_enters(&ATTACH),
        "When this permanent enters, attach all Equipment on the battlefield to this permanent.",
    );
}

/// Songstitcher.
#[test]
fn a_long_target_that_would_deal_damage_comes_after_this_turn() {
    static PREVENT: Effect = prevent_damage(
        Recipients::Permanents(target()),
        Prevention::All,
        None,
        PreventSide::By,
        true,
    );
    static SPELL_3: Ability = Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&PREVENT);
    let text = render_ability(&SPELL_3);
    assert_eq!(
        text,
        "Prevent all combat damage that would be dealt this turn by target creature with flying."
    );
}

/// Genesis and Moss-Pit Skeleton: a graveyard trigger about something else says where its card
/// is, and then need not say it again.
#[test]
fn an_upkeep_ability_of_a_graveyard_card_says_where_the_card_is() {
    static UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::You);
    static EFFECT: Effect = sequence(&[may(you(), &discard(you(), 1)), return_to_hand(this())]);
    static PUT: Effect = may(you(), &put_into_library(this(), LibraryPosition::Top));
    static CHECKED: Ability = Ability::triggered(&UPKEEP)
        .in_graveyard()
        .only_if(&exists(&this_card_in_graveyard()))
        .effect(&PUT);
    static CARD: CardDef = card(
        "Test Buried",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::triggered(&UPKEEP)
                .in_graveyard()
                .only_if(&exists(&this_card_in_graveyard()))
                .effect(&EFFECT)])],
    );
    static CHECKED: Ability = Ability::triggered(&UPKEEP)
        .in_graveyard()
        .only_if(&exists(&this_card_in_graveyard()))
        .effect(&PUT);
    let text = render(&CARD);
    assert!(
        text.starts_with("At the beginning of your upkeep, if this card is in your graveyard, "),
        "{text}"
    );
    assert!(text.contains("to your hand"), "{text}");
    assert!(!text.contains("from your graveyard"), "{text}");
    let put = render_ability(&CHECKED);
    assert!(!put.contains("from your graveyard"), "{put}");
    // A definition that never checks where its card is must not read as though it did.
    let unchecked = render_ability(&Ability::triggered(&UPKEEP).in_graveyard().effect(&PUT));
    assert!(!unchecked.contains("is in your graveyard"), "{unchecked}");
}

/// Mass Diminish: what a base size becomes says how long first.
#[test]
fn a_base_size_says_its_duration_first() {
    static SMALL: Effect = modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::SetBasePt(
            &Amount::Fixed(1),
            &Amount::Fixed(1),
        )],
        Duration::UntilYourNextTurn,
    );
    let small = render_ability(&Ability::spell().effect(&SMALL));
    assert!(small.starts_with("Until your next turn, "), "{small}");
}

/// Overwhelming Stampede: a spell that gives a keyword and then a size it works out.
#[test]
fn a_keyword_before_a_worked_out_size_says_the_duration_first() {
    static YOURS: Objects = permanents(Filter::Types(Types::CREATURE));
    static BIG: Amount = Amount::Greatest(Stat::Power, &YOURS);
    static STAMPEDE: Effect = modify(
        YOURS,
        &[
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::pt_by(&BIG, &BIG, crate::continuous::PtSigns::Plus),
        ],
        Duration::EndOfTurn,
    );
    let text = render_ability(&Ability::spell().where_x().effect(&STAMPEDE));
    assert!(text.starts_with("Until end of turn, "), "{text}");
}

/// Staff of the Death Magus and Dreadhound: two events that share a paragraph share a
/// "whenever".
#[test]
fn two_events_of_one_paragraph_are_joined_with_or() {
    static GAIN: Effect = gain_life(you(), 1);
    static CAST: Trigger = Trigger::casts(Players::You, Filter::Types(Types::CREATURE));
    static ENTERS: Trigger = Trigger::of(
        TriggerEvent::Enters,
        Subject::A(Filter::Subtype(Subtype::Swamp)),
    );
    static STAFF: CardDef = card(
        "Test Staff",
        &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
            Ability::triggered(&CAST).effect(&GAIN),
            Ability::triggered(&ENTERS)
                .effect(&GAIN)
                .in_paragraph_before(),
        ])],
    );
    static BURIED: Trigger = Trigger::of(
        TriggerEvent::PutIntoGraveyard {
            from: Some(Zone::Library),
        },
        Subject::A(Filter::Types(Types::CREATURE)),
    );
    static BOTH: Trigger = Trigger::of(
        TriggerEvent::Dies,
        Subject::A(Filter::Types(Types::CREATURE)),
    )
    .also(&BURIED);
    static DRAIN: Effect = lose_life(each_opponent(), 1);
    assert_eq!(
        render(&STAFF),
        "Whenever you cast a creature spell or a Swamp enters, you gain 1 life."
    );
    let text = render_ability(&Ability::triggered(&BOTH).effect(&DRAIN));
    assert!(
        text.contains(" dies or a creature card is put into "),
        "{text}"
    );
}

/// Electric Seaweed: an ability made for the turn by a permanent says so first.
#[test]
fn a_dies_ability_a_permanent_makes_for_the_turn_says_the_duration_first() {
    static DIES: Trigger = Trigger::of(
        TriggerEvent::Dies,
        Subject::Another(Filter::Types(Types::CREATURE)),
    )
    .until(Duration::EndOfTurn);
    static GAIN: Effect = gain_life(you(), 1);
    static GRANT: Effect = Effect::GrantTrigger {
        ability: crate::AbilityIx::new(1),
        player: None,
    };
    static CARD: CardDef = card(
        "Test Weed",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[when_enters(&GRANT), Ability::triggered(&DIES).effect(&GAIN)])],
    );
    let text = render(&CARD);
    assert!(
        text.contains("until end of turn, whenever another creature dies, "),
        "{text}"
    );
}

/// Chub Toad: a card that spells bushido out, calling its creature "it", keeps its words.
#[test]
fn bushido_spelled_out_is_not_named_bushido() {
    static PUMP: Effect = modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn);
    static TOAD: CardDef = card(
        "Test Toad",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&PUMP)])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])],
    );
    let text = render(&TOAD);
    assert!(text.starts_with("Whenever this creature blocks"), "{text}");
}

/// Phyrexian Scriptures and Canoptek Scarab Swarm.
#[test]
fn exiling_graveyards_and_counting_what_left_them() {
    static ALL: Effect = crate::prelude::exile(Objects::All {
        zone: Zone::Graveyard,
        filter: Filter::Whose(&Players::EachOpponent),
    });
    static TOKEN: CardDef = card("Test Token", &[Face::EMPTY.types(Types::CREATURE)]);
    static THEN: Effect = sequence(&[
        crate::prelude::exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        }),
        create_tokens(you(), &TOKEN, 1),
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&Objects::Matching(
                &Objects::Those,
                Filter::Types(Types::ARTIFACT),
            )),
        },
    ]);
    assert_says(
        &Ability::spell().effect(&ALL),
        "Exile all opponents' graveyards.",
    );
    let text = render_ability(&Ability::spell().effect(&THEN));
    assert!(text.contains("exiled this way"), "{text}");
}
