//! Phrases and passages that the shape of a definition alone decides.

use crate::prelude::*;
use crate::render::tests::one_face;
use crate::render::{render, render_ability, render_card_filter};
use crate::words::Words;
use crate::{Subject, Subtypes};

/// A player is named first among what a target may be, and a subtype before its card type.
#[test]
fn a_player_is_listed_first_beside_planeswalkers_and_a_subtype_of_creature() {
    static PREVENT: Ability = Ability::activated(Cost::of(ManaCost::generic(1), &[]))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::AnyOf(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::All(&[Filter::Subtype(Subtype::Sliver), creature()]),
            ]),
        ))
        .effect(&prevent_next_damage_to_any_target(1));
    assert_eq!(
        render_ability(&PREVENT),
        "{1}: Prevent the next 1 damage that would be dealt to target player, planeswalker, or \
         Sliver creature this turn."
    );
}

/// Damage dealt to each opponent is added up, so "at least 1" is damage to any of them.
#[test]
fn any_damage_to_the_opponents_is_damage_to_an_opponent() {
    static HUNTS: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
        .only_if(&Condition::Compare(
            Amount::DamageDealtByThisToPlayerThisTurn(Players::EachOpponent),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&HUNTS),
        "At the beginning of each end step, if this permanent dealt damage to an opponent this \
         turn, draw a card."
    );
}

/// Ordering every revealed card starts the passage with the target it then calls "that
/// creature".
#[test]
fn a_reveal_that_sizes_a_target_names_the_target_first() {
    const X: Amount = Amount::ManaValue(Objects::LastOfThose);
    static SPELL: Ability = Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            reveal_until(you(), nonland()),
            modify(
                target(),
                &[Modification::ModifyPtBy {
                    power: &X,
                    toughness: &X,
                    signs: PtSigns::PlusMinus,
                }],
                Duration::EndOfTurn,
            ),
            put_into_library(
                Objects::RevealedBy(&Players::You),
                LibraryPosition::BottomAnyOrder,
            ),
        ]));
    assert_eq!(
        render_ability(&SPELL),
        "Choose target creature. Reveal cards from the top of your library until you reveal a \
         nonland card. That creature gets +X/-X until end of turn, where X is that card's mana \
         value. Put all cards revealed this way on the bottom of your library in any order."
    );
}

/// Lands put onto the battlefield by a search become creatures together.
#[test]
fn searched_lands_that_become_creatures_are_still_lands() {
    static SPELL: Ability = Ability::spell().effect(&sequence(&[
        Effect::Search {
            player: Players::You,
            filter: Filter::Subtype(Subtype::Forest),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        },
        if_then(
            Condition::Paid(CastingKind::Kicker),
            &sequence(&[
                Effect::Untap(those()),
                modify(
                    those(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::SetColors(Colors::GREEN),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::Indefinite,
                ),
            ]),
        ),
    ]));
    assert_eq!(
        render_ability(&SPELL),
        "Search your library for up to two Forest cards, put them onto the battlefield tapped, \
         then shuffle. If this spell was kicked, untap all Forests put onto the battlefield this \
         way. They become 3/3 green creatures with haste that are still lands."
    );
}

/// A permission to look that outlasts the permission to play has a sentence of its own.
#[test]
fn a_look_that_outlasts_the_permission_to_play_is_said() {
    static HIDES: Ability =
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library(&Players::You, 1),
                    viewer: Players::You,
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::WhileSource(SourceBound::REMAINS),
                CastTerms::PLAIN.free().played(),
            ),
        ]));
    assert_eq!(
        render_ability(&HIDES),
        "Whenever this permanent deals combat damage to a player, exile the top card of your \
         library face down. You may look at that card for as long as it remains exiled. You may \
         play that card without paying its mana cost for as long as this permanent remains on \
         the battlefield."
    );
}

/// Playing a card and playing a land or casting a spell are distinct trigger events.
#[test]
fn playing_a_card_names_a_card() {
    static CARD: Trigger = Trigger::plays_card(Players::You, ZoneSet::ALL, Filter::Any);
    static LAND_OR_SPELL: Trigger = Trigger::plays_from(Players::You, ZoneSet::ALL);
    static DRAW_FOR_CARD: Ability = Ability::triggered(&CARD).effect(&draw(you(), 1));
    static DRAW_FOR_LAND_OR_SPELL: Ability =
        Ability::triggered(&LAND_OR_SPELL).effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&DRAW_FOR_CARD),
        "Whenever you play a card, draw a card."
    );
    assert_eq!(
        render_ability(&DRAW_FOR_LAND_OR_SPELL),
        "Whenever you play a land or cast a spell, draw a card."
    );
}

/// A choice of one among the creatures with the least power says who breaks a tie.
#[test]
fn the_least_powerful_creature_is_destroyed_with_its_tie_rule() {
    static LEAST: Filter = Filter::All(&[
        creature(),
        Filter::stat(
            Stat::Power,
            Comparison::AtMost,
            StatValue::Amount(&Amount::Least(Stat::Power, &permanents(creature()))),
        ),
    ]);
    static DESTROYS: Effect = sequence(&[
        choose(
            you(),
            permanents(LEAST),
            Prompt::new(Purpose::Choose).most(1),
        ),
        destroy_without_regeneration(those()),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&DESTROYS)),
        "Destroy the creature with the least power. It can't be regenerated. If two or more \
         creatures are tied for least power, you choose one of them."
    );
}

/// Only the enchanted permanent's controller can sacrifice it.
#[test]
fn the_enchanted_permanent_is_sacrificed_by_its_controller() {
    static ACID: CardDef = one_face(
        "Reality Acid",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .subtypes(Subtypes::of(&[Subtype::Aura]))
            .abilities(&[
                Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
                Ability::triggered(&Trigger::LEAVES).effect(&sacrifice(Objects::Matching(
                    &Objects::AttachedTo,
                    Filter::Any,
                ))),
            ])],
    );
    assert_eq!(
        render(&ACID),
        "Enchant permanent\nWhen this Aura leaves the battlefield, enchanted permanent's \
         controller sacrifices it."
    );
}

/// Creatures you own go to your hand, and a creature with the trigger is one of them.
#[test]
fn a_creature_of_yours_returned_to_hand_includes_this_one() {
    static RIDERS: CardDef = one_face(
        "Stormfront Riders",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&[
            when_enters(&sequence(&[
                choose_cards_among(you(), permanents(creature_you_control()), 2),
                return_to_hand(those()),
            ])),
            Ability::triggered(&Trigger::of(
                TriggerEvent::ReturnedToHand,
                Subject::A(Filter::All(&[creature(), Filter::Owned(&Players::You)])),
            ))
            .effect(&draw(you(), 1)),
        ])],
    );
    assert_eq!(
        render(&RIDERS),
        "When this creature enters, return two creatures you control to their owner's hand.\n\
         Whenever this creature or another creature is returned to your hand from the \
         battlefield, draw a card."
    );
}

/// A choice in a revealed hand and the move onto the battlefield are one sentence.
#[test]
fn a_card_chosen_in_a_revealed_hand_is_put_from_it() {
    static URGE: CardDef = one_face(
        "Treacherous Urge",
        &[Face::EMPTY.types(Types::INSTANT).abilities(&[
            Ability::spell()
                .target(&TargetSpec::opponent())
                .effect(&sequence(&[
                    reveal(hand_of(&target_player())),
                    may_choose(
                        you(),
                        cards_in(Zone::Hand, &target_player(), creature()),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&onto_battlefield_under(those(), you())),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    delay_with(1, those()),
                ])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&sacrifice(carried_objects_you_control())),
        ])],
    );
    assert_eq!(
        render(&URGE),
        "Target opponent reveals their hand. You may put a creature card from it onto the \
         battlefield under your control. That creature gains haste. Sacrifice it at the \
         beginning of the next end step."
    );
}

/// A creature compared with the triggering one by their sums has "the same total".
#[test]
fn an_equal_sum_of_power_and_toughness_is_the_same_total() {
    static SAME: Filter = Filter::All(&[
        creature(),
        Filter::stat(
            Stat::PowerPlusToughness,
            Comparison::Equal,
            StatValue::Amount(&Amount::Sum(
                &Amount::Power(Objects::TriggeredOn),
                &Amount::Toughness(Objects::TriggeredOn),
            )),
        ),
    ]);
    assert_eq!(
        render_card_filter(SAME, &Words::NONE),
        "a creature card with the same total power and toughness"
    );
}

/// A creature cast from a hand by its owner, who is you, is one you cast from your hand.
#[test]
fn a_creature_you_own_cast_from_a_hand_is_one_you_cast() {
    static PAIRS: Ability =
        Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::A(creature())))
            .only_if(&Condition::All(&[
                Condition::CastFrom(Objects::TriggeredOn, Zone::Hand),
                Condition::Is(Objects::TriggeredOn, Filter::Owned(&Players::You)),
            ]))
            .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&PAIRS),
        "Whenever a creature enters, if you cast it from your hand, draw a card."
    );
}
