use crate::CounterKind;
use crate::Join;
use crate::Players;
use crate::SpecIx;
use crate::Wording;
use crate::effect::Recipients;
use crate::prelude::creature_you_control;
use crate::prelude::{
    Ability, Amount, Effect, TargetSpec, add_counters, counter, deal_damage_to_any_target,
    discard_at_random, draw, each_player, for_each_player, gain_life, hand_of, lose_life, may,
    mill, return_to_hand, scry, sequence, target, that_player, this, you,
};
use crate::render::{render_ability, render_worded};
use crate::trigger::{Subject, Trigger};

/// Fuel for the Cause: "Counter target spell, then proliferate."
#[test]
fn a_counter_then_proliferate_is_one_sentence() {
    static SPELL: TargetSpec = TargetSpec::spell();
    static SEQ: Effect = sequence(&[counter(target()), Effect::Proliferate]);
    let ability = Ability::spell().target(&SPELL).effect(&SEQ);
    assert_eq!(
        render_ability(&ability),
        "Counter target spell, then proliferate."
    );
}

/// Ring of Renewal: "Discard a card at random, then draw two cards."
#[test]
fn a_random_discard_then_draw_is_one_sentence() {
    static SEQ: Effect = sequence(&[discard_at_random(you(), Amount::Fixed(1)), draw(you(), 2)]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&SEQ)),
        "Discard a card at random, then draw two cards."
    );
}

/// Contrast: a targeted optional return after a mill is never joined, because Oracle's choice
/// happens on resolution and names no target.
#[test]
fn a_targeted_optional_return_after_a_mill_stays_separate() {
    static SPELL: TargetSpec = TargetSpec::spell();
    static SEQ: Effect = sequence(&[mill(you(), 2), may(you(), &return_to_hand(target()))]);
    let ability = Ability::spell().target(&SPELL).effect(&SEQ);
    assert!(!render_ability(&ability).contains("cards, then you may"));
}

/// Arc Trail: "~ deals 2 damage to any target and 1 damage to any other target."
#[test]
fn damage_to_a_second_target_shares_the_sentence() {
    static TARGETS: [TargetSpec; 2] = [
        TargetSpec::any_target(),
        TargetSpec::any_target().distinct(),
    ];
    static SEQ: Effect = sequence(&[
        deal_damage_to_any_target(2),
        Effect::DealDamage {
            to: Recipients::target(SpecIx::new(1)),
            amount: Amount::Fixed(1),
        },
    ]);
    assert_eq!(
        render_ability(&Ability::spell().targeting(&TARGETS).effect(&SEQ)),
        "This spell deals 2 damage to any target and 1 damage to any other target."
    );
}

/// Goblin Lore: "Draw four cards, then discard three cards at random."
#[test]
fn a_draw_then_random_discard_is_one_sentence() {
    static SEQ: Effect = sequence(&[draw(you(), 4), discard_at_random(you(), Amount::Fixed(3))]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&SEQ)),
        "Draw four cards, then discard three cards at random."
    );
}

/// Snooping Page says "you draw a card and lose 1 life" where Dread Presence says "You draw a
/// card and you lose 1 life". A draw paired with a life loss names "you" at its start on every
/// card, so the card records only whether it names "you" again.
#[test]
fn a_card_records_that_it_joins_with_and_and_names_you() {
    static SEQ: Effect = sequence(&[draw(you(), 1), lose_life(you(), 1)]);
    let ability = Ability::spell().effect(&SEQ);
    let plain = Wording::of(0).joined(&[Join::And]);
    assert_eq!(
        render_worded(&ability, plain),
        "You draw a card and lose 1 life."
    );
    assert_eq!(
        render_worded(&ability, plain.says_you()),
        "You draw a card and you lose 1 life."
    );
}

/// An ability records as many joins as its text has.
#[test]
fn a_card_records_more_than_two_joins() {
    static SEQ: Effect = sequence(&[
        draw(you(), 1),
        scry(you(), 1),
        gain_life(you(), 2),
        mill(you(), 1),
    ]);
    assert_eq!(
        render_worded(
            &Ability::spell().effect(&SEQ),
            Wording::of(0).joined(&[Join::Then, Join::Stop, Join::StopThen]),
        ),
        "Draw a card, then scry 1. You gain 2 life. Then mill a card."
    );
}

/// Each recorded join is used in order, over the renderer's own choice. Gaining life names "you"
/// again, even after "and".
#[test]
fn recorded_joins_are_made_in_order() {
    static SEQ: Effect = sequence(&[draw(you(), 1), scry(you(), 1), gain_life(you(), 2)]);
    let ability = Ability::spell().effect(&SEQ);
    assert_eq!(
        render_worded(&ability, Wording::of(0).joined(&[Join::Then, Join::Stop])),
        "Draw a card, then scry 1. You gain 2 life."
    );
    assert_eq!(
        render_worded(
            &ability,
            Wording::of(0).joined(&[Join::Stop, Join::StopThen])
        ),
        "Draw a card. Scry 1. Then you gain 2 life."
    );
    assert_eq!(
        render_worded(&ability, Wording::of(0).joined(&[Join::And, Join::And])),
        "Draw a card, scry 1, and you gain 2 life."
    );
}

/// Rolling Hamsphere: "create three 1/1 red Hamster creature tokens, then it deals X damage".
/// Once a triggered ability has named its object, a joined instruction calls it "it".
#[test]
fn a_joined_instruction_of_a_trigger_calls_the_object_it() {
    static ALONE: Trigger =
        Trigger::attacks_alone(Subject::A(creature_you_control()), Players::You);
    static SEQ: Effect = sequence(&[draw(you(), 1), deal_damage_to_any_target(1)]);
    static TARGETS: [TargetSpec; 1] = [TargetSpec::any_target()];
    let ability = Ability::triggered(&ALONE).targeting(&TARGETS).effect(&SEQ);
    let text = render_worded(&ability, Wording::of(0).joined(&[Join::Then]));
    assert!(text.contains(", then it deals 1 damage"), "{text}");
}

/// Castle Locthwain: "Draw a card, then you lose 1 life." names "you" in one instruction only.
#[test]
fn you_is_said_in_the_listed_instructions_only() {
    static SEQ: Effect = sequence(&[draw(you(), 1), lose_life(you(), 1)]);
    assert_eq!(
        render_worded(
            &Ability::spell().effect(&SEQ),
            Wording::of(0).says_you_at(&[1]).joined(&[Join::Then]),
        ),
        "Draw a card, then you lose 1 life."
    );
}

/// River Heralds' Boon: one verb, "put", that two objects share.
#[test]
fn a_shared_verb_is_said_once() {
    static SEQ: Effect = sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        add_counters(this(), CounterKind::Charge, 1),
    ]);
    let text = render_worded(
        &Ability::spell().effect(&SEQ),
        Wording::of(0).joined(&[Join::AndShared]),
    );
    assert!(text.contains(" and a charge counter on "), "{text}");
}

/// Fraying Omnipotence: a life loss done for each player and a discard told to them all have one
/// subject, and each player's own hand is "their hand".
#[test]
fn an_instruction_for_each_player_shares_its_subject_with_the_next() {
    static SEQ: Effect = sequence(&[
        for_each_player(each_player(), &lose_life(that_player(), 2)),
        Effect::Discard {
            player: each_player(),
            count: Amount::Half {
                of: &Amount::Count(&hand_of(&Players::ThatPlayer)),
                round_up: true,
            },
        },
    ]);
    assert_eq!(
        render_worded(
            &Ability::spell().effect(&SEQ),
            Wording::of(0).joined(&[Join::Then]),
        ),
        "Each player loses 2 life, then discards half the cards in their hand, rounded up."
    );
}
