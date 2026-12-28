//! "Another target" is said only where it means something: [`TargetSpec::distinct`] never on
//! a first spec ([`Malformed::DistinctFirst`]) nor past the fourth
//! ([`Malformed::TooManyDistinct`]), and [`TargetSpec::other`] never on a spell, which has no
//! source to exclude ([`Malformed::OtherOnSpell`]).

use super::checked;
use crate::ability::Ability;
use crate::characteristics::Types;
use crate::check::Malformed;
use crate::cost::Cost;
use crate::effect::build::{nth_target, target};
use crate::effect::{Amount, Effect, Recipients};
use crate::filter::Filter;
use crate::index::SpecIx;
use crate::target::{TargetKind, TargetSpec};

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

static TAP_SECOND: Effect = Effect::Tap(nth_target(1));

const PLANESWALKER: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::Types(Types::PLANESWALKER),
);
const UP_TO_ONE: TargetSpec = TargetSpec::up_to_one(TargetKind::Permanent, C.filter);

static BESIDE_EITHER: [Ability; 1] = [Ability::spell()
    .targeting(&[PLANESWALKER, UP_TO_ONE.controlled_with_target(0)])
    .effect(&TAP_SECOND)];
static BESIDE_ITSELF: [Ability; 1] = [Ability::spell()
    .targeting(&[C, UP_TO_ONE.controlled_with_target(1)])
    .effect(&TAP_SECOND)];
static BESIDE_NONE: [Ability; 1] = [Ability::spell()
    .targeting(&[UP_TO_ONE, UP_TO_ONE.controlled_with_target(0)])
    .effect(&TAP_SECOND)];
static SEVERAL: [Ability; 1] = [Ability::spell()
    .targeting(&[
        TargetSpec::player(),
        TargetSpec::up_to(5, TargetKind::Permanent, C.filter).controlled_with_target(0),
    ])
    .effect(&TAP_SECOND)];
static EXACTLY_SEVERAL: [Ability; 1] = [Ability::spell()
    .targeting(&[
        TargetSpec::player(),
        TargetSpec::exactly(2, TargetKind::Permanent, C.filter).controlled_with_target(0),
    ])
    .effect(&TAP_SECOND)];
static REQUIRED: [Ability; 1] = [Ability::spell()
    .targeting(&[PLANESWALKER, C.controlled_with_target(0)])
    .effect(&TAP_SECOND)];

/// The earlier target must name one player, and a later spec referencing it (optional or
/// required outside a mode) may be the same object.
#[test]
fn an_optional_spec_may_follow_a_player_or_planeswalker() {
    assert_eq!(checked(&BESIDE_EITHER), Ok(()));
    assert_eq!(checked(&BESIDE_ITSELF), Err(Malformed::TargetsTogether));
    assert_eq!(checked(&BESIDE_NONE), Err(Malformed::TargetsTogether));
    assert_eq!(checked(&REQUIRED), Ok(()));
}

/// "Up to five target permanents that player controls": a fixed number would have to leave out the
/// players who control fewer, which the earlier target's options don't.
#[test]
fn up_to_several_may_follow_a_player() {
    assert_eq!(checked(&SEVERAL), Ok(()));
    assert_eq!(checked(&EXACTLY_SEVERAL), Err(Malformed::TargetsTogether));
}

static SHARES_WITH: [Ability; 1] = [Ability::spell()
    .targeting(&[C, C.sharing_card_type_with(0)])
    .effect(&TAP_SECOND)];
static SHARES_WITH_ITSELF: [Ability; 1] = [Ability::spell()
    .targeting(&[C, C.sharing_card_type_with(1)])
    .effect(&TAP_SECOND)];
static SHARES_WITH_A_PLAYER: [Ability; 1] = [Ability::spell()
    .targeting(&[TargetSpec::player(), C.sharing_card_type_with(0)])
    .effect(&TAP_SECOND)];
static SHARES_WITH_NONE: [Ability; 1] = [Ability::spell()
    .targeting(&[UP_TO_ONE, C.sharing_card_type_with(0)])
    .effect(&TAP_SECOND)];
static AT_MOST: [Ability; 1] = [Ability::spell()
    .targeting(&[C, C.with_mana_value_at_most_target(0)])
    .effect(&TAP_SECOND)];
static AT_MOST_ITSELF: [Ability; 1] = [Ability::spell()
    .targeting(&[C, C.with_mana_value_at_most_target(1)])
    .effect(&TAP_SECOND)];
static AT_MOST_A_PLAYER: [Ability; 1] = [Ability::spell()
    .targeting(&[TargetSpec::player(), C.with_mana_value_at_most_target(0)])
    .effect(&TAP_SECOND)];
static LINKED_TWICE: [Ability; 1] = [Ability::spell()
    .targeting(&[
        C,
        C.sharing_card_type_with(0)
            .with_mana_value_at_most_target(0),
    ])
    .effect(&TAP_SECOND)];
static SHARES_BY_FILTER: [Ability; 1] = [Ability::spell()
    .targeting(&[
        C,
        TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::SharesCardTypeWith(&target()),
        ])),
    ])
    .effect(&TAP_SECOND)];

/// The earlier target must be one permanent, and a filter alone has nothing to compare with.
#[test]
fn a_spec_may_share_a_card_type_with_one_earlier_permanent() {
    assert_eq!(checked(&SHARES_WITH), Ok(()));
    for refused in [
        &SHARES_WITH_ITSELF,
        &SHARES_WITH_A_PLAYER,
        &SHARES_WITH_NONE,
        &SHARES_BY_FILTER,
    ] {
        assert_eq!(checked(refused), Err(Malformed::TargetsTogether));
    }
}

/// The mana value is that of one earlier permanent, and a spec is compared in one way.
#[test]
fn a_spec_may_be_limited_by_the_mana_value_of_one_earlier_permanent() {
    assert_eq!(checked(&AT_MOST), Ok(()));
    for refused in [&AT_MOST_ITSELF, &AT_MOST_A_PLAYER, &LINKED_TWICE] {
        assert_eq!(checked(refused), Err(Malformed::TargetsTogether));
    }
}
