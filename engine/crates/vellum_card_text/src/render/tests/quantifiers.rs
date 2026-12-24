//! The words that say how many: "each of" several targets, "all" of every one, and the noun a
//! filter names.

use super::render_ability;
use crate::effect::build::{add_counters, destroy, modify, permanents, target};
use crate::target::TargetKind;
use crate::{
    Ability, CounterKind, Duration, Filter, Keywords, Modification, Objects, TargetSpec, Types,
};

const CREATURES: Filter = Filter::Types(Types::CREATURE);

#[test]
fn several_targets_each_take_the_counter() {
    static SPEC: TargetSpec = TargetSpec::up_to(2, TargetKind::Permanent, CREATURES);
    static ADD: crate::Effect = add_counters(target(), CounterKind::PlusOne, 1);
    assert_eq!(
        render_ability(&Ability::spell().target(&SPEC).effect(&ADD)),
        "Put a +1/+1 counter on each of up to two target creatures."
    );
}

#[test]
fn several_targets_gain_a_keyword_without_each() {
    static SPEC: TargetSpec = TargetSpec::up_to(2, TargetKind::Permanent, CREATURES);
    static GAIN: crate::Effect = modify(
        target(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&SPEC).effect(&GAIN)),
        "Up to two target creatures gain flying until end of turn."
    );
}

#[test]
fn every_other_creature_is_destroyed_as_all_of_them() {
    static DESTROY: crate::Effect = destroy(Objects::Other(&permanents(CREATURES)));
    assert_eq!(
        render_ability(&Ability::spell().effect(&DESTROY)),
        "Destroy all other creatures."
    );
}

#[test]
fn an_effect_for_the_turn_names_all_of_an_unowned_group() {
    static SHRINK: crate::Effect = modify(
        Objects::Other(&permanents(CREATURES)),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&SHRINK)),
        "All other creatures get -1/-1 until end of turn."
    );
}
