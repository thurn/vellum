//! Phrases Oracle text always uses for one shape of trigger or effect: costs that tap, offers to
//! cast one spell of a group, an exile that stops at a card, and what an amount named X decides.

use crate::effect::build::{
    cards_in, create_tokens, creature, exile_linked, for_each_object, if_then, lose_life, matching,
    modify, nonland, put_into_library, return_to_hand, sequence, target, those, you,
};
use crate::effect::{
    Amount, CastFace, Comparison, Condition, Effect, ExileMatch, LibraryPosition, Objects, Players,
    Span, Tally,
};
use crate::filter::Filter;
use crate::ids::{TurnStep, Zone};
use crate::phrases::when_enters;
use crate::render::{render, render_ability};
use crate::trigger::{Subject, Trigger, TriggerEvent};
use crate::{
    Ability, CardDef, Chosen, Cost, CostAction, CostPart, CounterKind, Duration, Face, Keywords,
    Measure, Modification, Subtype, TargetSpec, Types, card,
};

const fn may_cast(card: Objects, free_below: Option<Amount>) -> Effect {
    Effect::MayCast {
        player: Players::You,
        card,
        terms: &crate::CastTerms::FREE,
        free_below,
        copy: false,
        face: CastFace::Up,
        within_x: false,
        any_number: false,
        instead: None,
    }
}

fn spell(effect: &'static Effect) -> String {
    render_ability(&Ability::spell().effect(effect))
}

#[test]
fn a_cost_taps_an_untapped_permanent_you_control() {
    static TAP_ALLY: Ability = Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::Subtype(Subtype::Ally),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::graveyard_card(Filter::Any))
    .effect(&const { exile_linked(target()) });
    assert_eq!(
        render_ability(&TAP_ALLY),
        "Tap an untapped Ally you control: Exile target card from a graveyard."
    );
}

#[test]
fn a_cast_from_a_group_of_cards_is_of_one_spell() {
    const FROM_HAND: Effect = may_cast(
        cards_in(
            Zone::Hand,
            &Players::You,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ),
        None,
    );
    const FROM_EXILED: Effect = may_cast(
        matching(
            &Objects::ExiledWithThis,
            Filter::All(&[Filter::Subtype(Subtype::Ally), Filter::Owned(&Players::You)]),
        ),
        None,
    );
    assert_eq!(
        spell(&FROM_HAND),
        "You may cast a noncreature spell from your hand without paying its mana cost."
    );
    assert_eq!(
        spell(&FROM_EXILED),
        "You may cast an Ally spell from among cards you own exiled with this spell without \
         paying its mana cost."
    );
}

#[test]
fn one_spell_can_come_from_several_zones() {
    const CARDS: Objects = Objects::And(
        &cards_in(Zone::Hand, &you(), Filter::Any),
        &Objects::And(
            &cards_in(Zone::Graveyard, &you(), Filter::Any),
            &Objects::All {
                zone: Zone::Exile,
                filter: Filter::Owned(&you()),
            },
        ),
    );
    const CAST: Effect = crate::effect::build::may_cast_on(
        you(),
        CARDS,
        &crate::CastTerms::FREE.spells(&Filter::Supertypes(crate::Supertypes::LEGENDARY)),
    );
    assert_eq!(
        spell(&CAST),
        "You may cast a legendary spell from your hand, from your graveyard, or from among cards \
         you own in exile without paying its mana cost."
    );
}

#[test]
fn an_exile_until_a_card_names_that_card() {
    const LANDS: Amount = Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Subtype(Subtype::Mountain),
            Filter::Whose(&Players::You),
        ]),
    });
    const UNTIL: Effect = Effect::ExileUntil {
        player: Players::You,
        matching: ExileMatch::Card {
            filter: nonland(),
            below: None,
        },
        when_found: &for_each_object(
            those(),
            &sequence(&[
                may_cast(Objects::Each, Some(LANDS)),
                if_then(
                    Condition::Not(&Condition::Did),
                    &return_to_hand(Objects::Each),
                ),
            ]),
        ),
    };
    assert_eq!(
        spell(&UNTIL),
        "Exile cards from the top of your library until you exile a nonland card. You may cast \
         that card without paying its mana cost if the spell's mana value is less than the \
         number of Mountains you control. If you don't cast that card this way, put it into \
         your hand."
    );
}

#[test]
fn an_owner_chooses_between_a_place_near_the_top_and_the_bottom() {
    const SECOND_OR_BOTTOM: Effect =
        put_into_library(target(), LibraryPosition::FromTopOrBottom(2));
    static ABILITY: Ability = Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&SECOND_OR_BOTTOM);
    assert_eq!(
        render_ability(&ABILITY),
        "The owner of target creature puts it into their library second from the top or on the \
         bottom."
    );
}

#[test]
fn a_dying_creature_or_land_leaves_out_this_creature_only() {
    static LOST: Trigger = Trigger::of(
        TriggerEvent::PutIntoGraveyard {
            from: Some(Zone::Battlefield),
        },
        Subject::A(Filter::AnyOf(&[
            Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::OneOf(&Objects::This)),
            ]),
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ])),
    );
    static ABILITY: Ability =
        Ability::triggered(&LOST).effect(&const { crate::effect::build::draw(you(), 1) });
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever another creature you control or a land you control is put into a graveyard \
         from the battlefield, draw a card."
    );
}

#[test]
fn an_amount_a_later_condition_reads_is_named_x() {
    const SACRIFICED: Amount =
        Amount::Tally(Players::You, Tally::PermanentsSacrificed, Span::ThisTurn);
    const PUT_THEN_CHECK: Effect = sequence(&[
        Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: SACRIFICED,
        },
        if_then(
            Condition::Compare(SACRIFICED, Comparison::AtLeast, Amount::Fixed(3)),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            ),
        ),
    ]);
    static ABILITY: Ability = Ability::triggered(&const { Trigger::attack(Players::You) })
        .target(&TargetSpec::creature())
        .effect(&PUT_THEN_CHECK);
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever you attack, put X +1/+1 counters on target creature, where X is the number of \
         permanents you've sacrificed this turn. If X is three or more, that creature gains \
         lifelink until end of turn."
    );
}

#[test]
fn one_ability_with_an_enters_and_an_upkeep_trigger_names_both() {
    static TOKEN: CardDef = card(
        "Bird Token",
        &[Face {
            types: Types::CREATURE,
            power: Some(1),
            toughness: Some(1),
            ..Face::EMPTY
        }],
    );
    static EFFECT: Effect = sequence(&[lose_life(you(), 1), create_tokens(you(), &TOKEN, 1)]);
    static CARD: CardDef = card(
        "Test Pursuit",
        &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[
                when_enters(&EFFECT),
                Ability::triggered(&const { Trigger::step(TurnStep::Upkeep, Players::You) })
                    .effect(&EFFECT)
                    .in_paragraph_before(),
            ],
            ..Face::EMPTY
        }],
    );
    assert!(
        render(&CARD).starts_with(
            "When this enchantment enters and at the beginning of your upkeep, you lose 1 life \
             and create "
        ),
        "{}",
        render(&CARD)
    );
}

#[test]
fn a_condition_on_this_creature_makes_it_the_antecedent() {
    static ABILITY: Ability = Ability::triggered(
        &const { Trigger::step(TurnStep::End, Players::You) },
    )
    .only_if(&Condition::Is(Objects::This, Filter::Tapped))
    .effect(&const { crate::effect::build::add_counters(Objects::This, CounterKind::PlusOne, 1) });
    assert_eq!(
        render_ability(&ABILITY),
        "At the beginning of your end step, if this permanent is tapped, put a +1/+1 counter on \
         it."
    );
}
