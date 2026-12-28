//! The words a card records where Oracle says one thing two ways, each against the same
//! definition with no mark.

use crate::effect::build::{
    destroy, modify, permanents, return_to_hand, that_card_from_your_graveyard,
};
use crate::phrases::{creature_you_control, damage_times};
use crate::render::{render_ability, render_worded};
use crate::{
    Ability, DamageMatch, Duration, Filter, Keywords, Modification, Players, Replacement, Trigger,
    Types, Wording,
};

#[test]
fn a_group_is_spoken_of_one_at_a_time_only_where_the_card_says_each() {
    static GONE: crate::Effect = destroy(permanents(creature_you_control()));
    let ability = Ability::spell().effect(&GONE);
    assert_eq!(
        render_ability(&ability),
        "Destroy all creatures you control."
    );
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_each()),
        "Destroy each creature you control."
    );
}

#[test]
fn a_restricted_group_gains_a_keyword_one_at_a_time_where_the_card_says_each() {
    static FLY: crate::Effect = modify(
        permanents(creature_you_control()),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    );
    let ability = Ability::spell().effect(&FLY);
    assert_eq!(
        render_ability(&ability),
        "Creatures you control gain flying until end of turn."
    );
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_each()),
        "Each creature you control gains flying until end of turn."
    );
}

#[test]
fn a_returned_card_goes_to_its_owner_or_to_you() {
    static BACK: crate::Effect = return_to_hand(that_card_from_your_graveyard());
    let ability = Ability::triggered(&Trigger::DIES).effect(&BACK);
    assert_eq!(
        render_ability(&ability),
        "When this permanent dies, return it to its owner's hand."
    );
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_your_hand()),
        "When this permanent dies, return it to your hand."
    );
}

#[test]
fn doubled_damage_is_an_instruction_or_a_condition() {
    const YOURS: DamageMatch = DamageMatch {
        source: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        to: None,
        combat: None,
    };
    static DOUBLED: Replacement = damage_times(&YOURS, 2);
    let ability = Ability::replacing(&DOUBLED);
    assert!(render_ability(&ability).starts_with("If a creature you control would deal damage"));
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_double_all()),
        "Double all damage that creatures you control would deal."
    );
}

const HAD: crate::Condition =
    crate::Condition::Is(crate::Objects::TriggeredOn, Filter::WithCounter(None));

#[test]
fn a_counter_of_any_kind_is_one_or_several() {
    static GAIN: crate::Effect = crate::effect::build::gain_life(crate::effect::build::you(), 2);
    let ability = Ability::triggered(&Trigger::DIES)
        .only_if(&HAD)
        .effect(&GAIN);
    assert!(render_ability(&ability).contains("if it had counters on it"));
    let marked = render_worded(&ability, Wording::of(0).says_a_counter());
    assert!(marked.contains("if it had a counter on it"));
}

#[test]
fn the_card_a_permanent_became_is_put_or_returned() {
    static TAKEN: crate::PutOnto =
        crate::effect::build::onto_battlefield_under(that_card_from_your_graveyard(), Players::You);
    static TAKE: crate::Effect = crate::effect::build::put_onto_battlefield(&TAKEN);
    let ability = Ability::triggered(&Trigger::DIES).effect(&TAKE);
    assert_eq!(
        render_ability(&ability),
        "When this permanent dies, return it to the battlefield under your control."
    );
    assert_eq!(
        render_worded(&ability, Wording::of(0).says_put_onto()),
        "When this permanent dies, put it onto the battlefield under your control."
    );
}
