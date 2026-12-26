//! "Another target" is said only where it means something: [`TargetSpec::distinct`] never on
//! a first spec ([`Malformed::DistinctFirst`]) nor past the fourth
//! ([`Malformed::TooManyDistinct`]), and [`TargetSpec::other`] never on a spell, which has no
//! source to exclude ([`Malformed::OtherOnSpell`]).

use super::checked;
use crate::ability::Ability;
use crate::check::Malformed;
use crate::cost::Cost;
use crate::effect::build::target;
use crate::effect::{Amount, Effect, Recipients};
use crate::index::SpecIx;
use crate::target::TargetSpec;

/// Two damage to the second target.
static DAMAGE: Effect = Effect::DealDamage {
    to: Recipients::target(SpecIx::new(1)),
    amount: Amount::Fixed(2),
};
static TAP: Effect = Effect::Tap(target());

const C: TargetSpec = TargetSpec::creature();

static LATER: [Ability; 1] = [Ability::spell()
    .targeting(&[TargetSpec::creature(), TargetSpec::any_target().distinct()])
    .effect(&DAMAGE)];
static FIRST: [Ability; 1] = [Ability::spell()
    .targeting(&[
        TargetSpec::creature().distinct(),
        TargetSpec::any_target().distinct(),
    ])
    .effect(&DAMAGE)];
static FOUR: [Ability; 1] = [Ability::spell()
    .targeting(&[C, C, C, C.distinct()])
    .effect(&TAP)];
static FIVE: [Ability; 1] = [Ability::spell()
    .targeting(&[C, C, C, C, C.distinct()])
    .effect(&TAP)];
static SIX: [Ability; 1] = [Ability::spell()
    .targeting(&[C, C, C, C, C, C.distinct()])
    .effect(&TAP)];
static SPELL: [Ability; 1] = [Ability::spell()
    .targeting(&[TargetSpec::creature().other()])
    .effect(&TAP)];
static ACTIVATED: [Ability; 1] = [Ability::activated(Cost::NONE)
    .targeting(&[TargetSpec::creature().other()])
    .effect(&TAP)];

#[test]
fn a_distinct_spec_follows_another() {
    assert_eq!(checked(&LATER), Ok(()));
    assert_eq!(checked(&FIRST), Err(Malformed::DistinctFirst));
}

#[test]
fn at_most_five_specs_are_linked() {
    assert_eq!(checked(&FOUR), Ok(()));
    assert_eq!(checked(&FIVE), Ok(()));
    assert_eq!(checked(&SIX), Err(Malformed::TooManyDistinct));
}

#[test]
fn other_is_for_an_ability_with_a_source() {
    assert_eq!(checked(&SPELL), Err(Malformed::OtherOnSpell));
    assert_eq!(checked(&ACTIVATED), Ok(()));
}
