//! Back-references, self-references and lists as Oracle text words them: "they control",
//! "cast this spell", "their hand", "it" after another object was named. Each definition is
//! written the way its card's file writes it, and each assertion is the card's Oracle text.

use crate::prelude::*;
use crate::render::{render_ability, render_worded};
use crate::{Dealing, DealtTo, Subject};

/// "Deals damage to that player equal to the number of Swamps they control" (Karma).
#[test]
fn the_player_dealt_damage_controls_what_they_control() {
    static ABILITY: Ability =
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .recipient_first()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::ThatPlayer),
                ]))),
            });
    let text = render_ability(&ABILITY);
    assert!(
        text.ends_with("equal to the number of Swamps they control."),
        "{text}"
    );
}

/// "Deals damage to target player equal to the number of cards in that player's hand" (Storm
/// Seeker): the player is named where it is dealt the damage.
#[test]
fn a_target_player_is_named_before_the_count_of_its_cards() {
    static ABILITY: Ability = Ability::spell()
        .recipient_first()
        .target(&TargetSpec::player())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Count(&hand_of(&target_player())),
        });
    let text = render_ability(&ABILITY);
    assert!(
        text.ends_with("to target player equal to the number of cards in that player's hand."),
        "{text}"
    );
}

/// "Whenever a land an opponent controls enters, that player loses 2 life" (Polluted Bonds).
#[test]
fn the_controller_of_what_an_opponent_has_enter_is_that_player() {
    static LANDS: Trigger = Trigger::of(
        TriggerEvent::Enters,
        Subject::A(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::EachOpponent),
        ])),
    );
    static ABILITY: Ability =
        Ability::triggered(&LANDS).effect(&lose_life(Players::ControllerOf(that_card()), 2));
    let text = render_ability(&ABILITY);
    assert!(text.ends_with("that player loses 2 life."), "{text}");
}

/// Three or more targets make one list (Decimate).
#[test]
fn three_or_more_objects_are_a_list() {
    static ABILITY: Ability = Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
            TargetSpec::creature(),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&destroy(Objects::And(
            &target(),
            &Objects::And(&nth_target(1), &nth_target(2)),
        )));
    assert_eq!(
        render_ability(&ABILITY),
        "Destroy target artifact, target creature, and target land."
    );
}

/// "Return target card from an opponent's graveyard to their hand" (Forcemage Advocate).
#[test]
fn a_card_in_an_opponents_graveyard_goes_to_their_hand() {
    static ABILITY: Ability = Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Owned(&Players::EachOpponent),
        ))
        .effect(&return_to_hand(target()));
    let text = render_ability(&ABILITY);
    assert!(text.ends_with("to their hand."), "{text}");
}

/// "Destroy target nonartifact, nonblack creature. That creature can't be regenerated."
/// (Nekrataal): a comma between two adjectives still names one creature.
#[test]
fn a_noun_reads_past_a_list_of_adjectives() {
    static ABILITY: Ability = Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()));
    let worded = Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))]);
    let text = render_worded(&ABILITY, worded);
    assert!(
        text.ends_with("That creature can't be regenerated."),
        "{text}"
    );
}

/// "Whenever a Sliver deals combat damage to a creature, destroy that creature." (Toxin
/// Sliver): the noun is the damaged permanent's, not the Sliver's.
#[test]
fn the_damaged_permanent_of_a_trigger_is_that_creature() {
    static ABILITY: Ability = Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::Subtype(Subtype::Sliver)),
        Dealing::Combat,
        DealtTo::Permanent(&creature()),
    ))
    .effect(&destroy(that_card()));
    let worded = Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))]);
    let text = render_worded(&ABILITY, worded);
    assert!(text.ends_with("destroy that creature."), "{text}");
}

/// "When this creature is put into your graveyard from the battlefield, you may return it
/// to your hand." (Zodiac Dragon's definition with the newer word).
#[test]
fn an_object_put_into_a_graveyard_is_it() {
    static ABILITY: Ability = Ability::triggered(
        &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) },
    )
    .effect(&return_to_hand(that_card()));
    let worded = Wording::of(0).refers(&[(1, Reference::It)]);
    let text = render_worded(&ABILITY, worded);
    assert!(text.ends_with("return it to your hand."), "{text}");
}
