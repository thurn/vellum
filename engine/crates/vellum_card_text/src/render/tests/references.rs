//! The words a card records for the objects its text names again ([`crate::Wording::refers`]),
//! and the ones that the renderer leaves out because they would name another object.

use crate::continuous::{Duration, Modification};
use crate::effect::{Amount, Condition, Effect, Objects, Players, Recipients};
use crate::prelude::{
    Ability, Subtype, TargetSpec, Trigger, Types, attach, controller_of, creature,
    deal_damage_to_any_target, destroy, may, modify, sequence, target, this, you,
};
use crate::render::{render_ability, render_worded};
use crate::{Filter, Keywords, Reference, ReferenceNoun, Subject, TriggerEvent, Wording};

const THAT_CREATURE: Reference = Reference::That(ReferenceNoun::Creature);

/// Abattoir Ghoul: "Whenever a creature dealt damage by this creature this turn dies, you gain
/// life equal to that creature's toughness."
#[test]
fn a_recorded_noun_takes_the_possessive_of_its_place() {
    static DIES: Trigger = Trigger::of(
        TriggerEvent::Dies,
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::DealtDamageByThisThisTurn,
        ])),
    );
    static GAIN: Effect = Effect::GainLife {
        player: Players::You,
        amount: Amount::Toughness(Objects::TriggeredOn),
    };
    let ability = Ability::triggered(&DIES).effect(&GAIN);
    assert!(render_ability(&ability).ends_with("you gain life equal to its toughness."));
    // The first word that names an object is "this permanent", in the trigger.
    let text = render_worded(&ability, Wording::of(0).refers(&[(1, THAT_CREATURE)]));
    assert!(
        text.ends_with("you gain life equal to that creature's toughness."),
        "{text}"
    );
}

/// Spark Mage: "Whenever this creature deals combat damage to a player, you may have it deal 1
/// damage to target creature that player controls."
#[test]
fn it_replaces_the_name_of_the_object_named_last() {
    static HITS: Trigger = Trigger::of(TriggerEvent::Dies, Subject::This);
    static DAMAGE: Effect = deal_damage_to_any_target(1);
    static MAY: Effect = may(you(), &DAMAGE);
    static ANY: TargetSpec = TargetSpec::any_target();
    let ability = Ability::triggered(&HITS).target(&ANY).effect(&MAY);
    let with = |word| render_worded(&ability, Wording::of(0).refers(word));
    assert_eq!(
        with(&[(1, Reference::It)]),
        "When this permanent dies, you may have it deal 1 damage to any target."
    );
    assert_eq!(
        with(&[(1, Reference::Name)]),
        "When this permanent dies, you may have this permanent deal 1 damage to any target."
    );
}

/// A parse that gives a card's own bonus to the wrong object: the text says "Whenever another
/// creature attacks, it gains haste" and the definition gives this object haste. "It" would
/// read as the attacker, and so would "that creature", so neither is written.
#[test]
fn a_word_that_would_name_another_object_is_left_out() {
    static ATTACKS: Trigger = Trigger::of(
        TriggerEvent::Attacks,
        Subject::Another(Filter::Types(Types::CREATURE)),
    );
    static HASTE: Effect = modify(
        Objects::This,
        &[Modification::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    );
    let ability = Ability::triggered(&ATTACKS).effect(&HASTE);
    let plain = render_ability(&ability);
    assert!(plain.contains("this permanent gains haste"), "{plain}");
    for word in [Reference::It, THAT_CREATURE] {
        let marks: &'static [(u8, Reference)] = Box::leak(Box::new([(0, word)]));
        assert_eq!(render_worded(&ability, Wording::of(0).refers(marks)), plain);
    }
}

/// Hidden Spider: "Whenever an opponent casts a creature spell with flying, if this permanent is
/// an enchantment, it becomes a 3/5 Spider creature with reach." A parse changes the spell in
/// place of the permanent. "It" after "if this permanent" is the permanent, so the text goes on
/// saying "that spell", and the draft fails its comparison with the Oracle text.
#[test]
fn it_never_hides_that_the_definition_changes_the_wrong_object() {
    static CASTS: Trigger = Trigger::casts(Players::EachOpponent, Filter::Types(Types::CREATURE));
    static ENCHANTMENT: Condition = Condition::Is(this(), Filter::Types(Types::ENCHANTMENT));
    static REACH: Effect = modify(
        Objects::TriggeredOn,
        &[Modification::AddKeywords(Keywords::REACH)],
        Duration::Indefinite,
    );
    let ability = Ability::triggered(&CASTS)
        .only_if(&ENCHANTMENT)
        .effect(&REACH);
    let text = render_worded(&ability, Wording::of(0).refers(&[(1, Reference::It)]));
    assert!(
        text.contains("enchantment, that spell gains reach"),
        "{text}"
    );
    assert_eq!(text, render_ability(&ability));
}

/// The card's name is only ever this object, and "that creature" is no land.
#[test]
fn a_target_is_called_neither_the_card_nor_what_it_cannot_be() {
    static DAMAGE: Effect = Effect::DealDamage {
        to: Recipients::Players(controller_of(target())),
        amount: Amount::Fixed(1),
    };
    static STEPS: Effect = sequence(&[destroy(target()), DAMAGE]);
    static LAND: TargetSpec = TargetSpec::permanent(Filter::Types(Types::LAND));
    static CREATURE: TargetSpec = TargetSpec::permanent(creature());
    let land = Ability::spell().target(&LAND).effect(&STEPS);
    let plain = render_ability(&land);
    // The words are "this spell", then the possessive of the target.
    assert_eq!(
        render_worded(&land, Wording::of(0).refers(&[(1, Reference::Name)])),
        plain
    );
    assert_eq!(
        render_worded(&land, Wording::of(0).refers(&[(1, THAT_CREATURE)])),
        plain
    );
    // After "this spell deals 1 damage to", "its controller" would be the spell's.
    let creature = Ability::spell().target(&CREATURE).effect(&STEPS);
    let plain = render_ability(&creature);
    assert!(
        plain.ends_with("deals 1 damage to that creature's controller."),
        "{plain}"
    );
    assert_eq!(
        render_worded(&creature, Wording::of(0).refers(&[(1, Reference::It)])),
        plain
    );
}

/// A mark whose number no word of the text has changes nothing.
#[test]
fn a_mark_past_the_end_of_the_text_is_ignored() {
    static GROW: Effect = modify(
        this(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    );
    let ability = Ability::spell().effect(&GROW);
    assert_eq!(
        render_worded(&ability, Wording::of(0).refers(&[(9, Reference::It)])),
        render_ability(&ability)
    );
}

/// What is attached can't be its own host, so "it" there is the object named before the verb.
#[test]
fn the_host_of_an_attachment_may_be_it_after_what_is_attached() {
    static ATTACKS: Trigger = Trigger::ATTACKS;
    static EQUIPMENT: TargetSpec = TargetSpec::permanent(Filter::Subtype(Subtype::Equipment));
    static ATTACH: Effect = attach(target(), this());
    let ability = Ability::triggered(&ATTACKS)
        .target(&EQUIPMENT)
        .effect(&ATTACH);
    let text = render_worded(&ability, Wording::of(0).refers(&[(1, Reference::It)]));
    assert!(text.ends_with("target Equipment to it."), "{text}");
}
